//! Law (c) sample grids, one cut plane at a time (#5625) - the same uniform-grid range search as `sample_grid` (de Berg et al., "Computational Geometry"), our own batching so one grid reserves one plane.

use super::laws::{boundary_samples, dist2_seg};
use super::reach::ReachStats;
use super::reach_points::{reach_cut, reach_points, reach_step};
use super::rest::Rest;
use super::sample_grid::SampleGrid;
use super::types::{VerifyContext, Warning};
use super::upright::is_upright;
use crate::cl::{Move, MoveKind, Toolpath};
use crate::geo2d::{Point2, Region};

/// One band's upright or leaning column, after the skip the law names.
struct Column {
    offx: f64,
    offy: f64,
    r_band: f64,
    lo: f64,
    dip: f64,
}

/// Sample-only hits of one move: one slot per band of the shank, then of
/// the holder. `Some(true)` is part (the search stops), `Some(false)` is
/// stock, `None` is clean so far.
#[derive(Clone)]
struct MoveHits {
    groups: [Vec<Option<bool>>; 2],
}

/// Index every plane's own boundary samples, one plane at a time, and
/// report the same shank and sweep warnings as one pooled grid.
///
/// The verdict of a band is a max over samples (part outranks stock
/// outranks clean). A sample's plane is not an input. Order and a
/// repeated sample cannot move the max, so a grid that holds one plane
/// and is dropped before the next plane convicts exactly the moves the
/// single grid convicted. The sweep (c3) reads the same batches. Its
/// stock filter waits until every plane has reported, because a move
/// is skipped only when law (c) has already named the part.
pub(super) fn judge(
    path: &Toolpath,
    cx: &VerifyContext,
    rest: &Rest,
    chord_tol: f64,
    warns: &mut Vec<Warning>,
    stats: &mut ReachStats,
) {
    let r = cx.tool.radius;
    let (kerf_tol, grow) = (cx.tightened(cx.gouge_tol), cx.band_growth());
    let z_deepest = path
        .moves
        .iter()
        .filter(|m| m.kind != MoveKind::Rapid)
        .map(|m| m.from.z.min(m.to.z))
        .fold(f64::INFINITY, f64::min);
    let judged = super::Cutter::judged(cx.tool, cx.cutter);
    let groups = [judged.shank_bands(), judged.holder_bands()];
    let bands: Vec<(f64, f64, f64)> = groups.iter().flat_map(|g| g.iter().copied()).collect();
    let radii = bands.iter().filter(|b| b.1 > 0.0 && b.2 > 0.0).map(|b| b.1);
    let (narrow, wide) = radii.fold((f64::INFINITY, 0.0f64), |(n, w), b| (n.min(b), w.max(b)));
    // The width moves the cost only, never a verdict (the same cell the
    // single grid used).
    let cell = (narrow / 2.0).max(wide / 8.0) + grow + 1e-9;
    let step = reach_step(r, &bands, chord_tol);
    let deepest_island: Option<Option<Region>> = cx.model.map(|f| rest.islands_at(f, z_deepest));
    let part_at = |q: Point2| -> bool {
        !cx.region.contains(q)
            || deepest_island
                .as_ref()
                .and_then(|o| o.as_ref())
                .is_some_and(|s| s.contains(q))
    };
    let in_stock = |q: Point2| -> bool { rest.in_stock(q) };
    let mut hits = vec![
        MoveHits {
            groups: [vec![None; groups[0].len()], vec![None; groups[1].len()]]
        };
        path.moves.len()
    ];
    let mut sweep_hit = vec![None; path.moves.len()];
    // Plane counters land after the closure: it writes `sample_tests` on `stats`.
    let (slices, max_raw, raw_sum) = for_each_grid(cx, rest, cell, &mut |grid| {
        scan_grid(
            path, cx, rest, &groups, r, kerf_tol, grow, chord_tol, step, grid, &in_stock, &part_at,
            &mut hits, stats,
        );
        super::sweep_batch::fold_sweep_samples(
            path,
            &bands,
            r,
            (kerf_tol, grow),
            chord_tol,
            grid.samples(),
            &in_stock,
            &|q: Point2| rest.surface_steps(q),
            &part_at,
            &mut sweep_hit,
        );
    });
    stats.slices += slices;
    stats.max_raw = stats.max_raw.max(max_raw);
    stats.raw_sum = stats.raw_sum.saturating_add(raw_sum);
    let mut shanked = Vec::new();
    let mut shanked_part = Vec::new();
    close_moves(
        path,
        cx,
        rest,
        &groups,
        r,
        kerf_tol,
        grow,
        chord_tol,
        step,
        &hits,
        warns,
        &mut shanked,
        &mut shanked_part,
    );
    let columns = super::hidden_span::Columns::new(None);
    warns.extend(super::sweep_batch::finish_sweep_hits(
        path,
        &bands,
        r,
        (kerf_tol, grow),
        chord_tol,
        &shanked,
        &shanked_part,
        &sweep_hit,
        &in_stock,
        &|q: Point2| rest.surface_steps(q),
        &part_at,
        &|bx, h, probes, heights, upto| {
            rest.hidden_in_cover(bx, h, probes, heights, upto, &columns)
        },
    ));
}

/// Region and stock first, then each distinct cut plane on its own.
/// An empty plane still counts, as the old loop did.
fn for_each_grid(
    cx: &VerifyContext,
    rest: &Rest,
    cell: f64,
    each: &mut dyn FnMut(&SampleGrid),
) -> (usize, usize, usize) {
    let mut max_raw = 0usize;
    let mut raw_sum = 0usize;
    let mut base = boundary_samples(cx.region);
    if let Some(s) = cx.stock {
        base.extend(boundary_samples(s));
    }
    emit(&base, cell, &mut max_raw, &mut raw_sum, each);
    let Some(facets) = cx.model else {
        return (0, max_raw, raw_sum);
    };
    let mut zs: Vec<u64> = rest.cut().iter().map(|c| c.2.to_bits()).collect();
    zs.sort_unstable();
    zs.dedup();
    let mut slices = 0usize;
    for k in zs {
        slices += 1;
        let raw = rest
            .reach_slice(facets, f64::from_bits(k))
            .map(|s| boundary_samples(s.region()))
            .unwrap_or_default();
        emit(&raw, cell, &mut max_raw, &mut raw_sum, each);
    }
    (slices, max_raw, raw_sum)
}

fn emit(
    raw: &[Point2],
    cell: f64,
    max_raw: &mut usize,
    raw_sum: &mut usize,
    each: &mut dyn FnMut(&SampleGrid),
) {
    if raw.is_empty() {
        return;
    }
    *max_raw = (*max_raw).max(raw.len());
    *raw_sum = raw_sum.saturating_add(raw.len());
    let grid = SampleGrid::new(raw, cell);
    each(&grid);
}

fn band_column(
    lean: Option<[f64; 3]>,
    above: f64,
    band_r: f64,
    band_len: f64,
    tool_r: f64,
) -> Option<Column> {
    if band_len <= 0.0 || band_r <= 0.0 || (lean.is_none() && band_r <= tool_r) {
        return None;
    }
    let (offx, offy, r_band, lo, dip) = match lean {
        None => (0.0, 0.0, band_r, above, 0.0),
        Some(a) => {
            let col = super::tilt_band::lean(&a, above, band_r, band_len);
            (col.off.0, col.off.1, col.r, col.lo, col.dip)
        }
    };
    Some(Column {
        offx,
        offy,
        r_band,
        lo,
        dip,
    })
}

#[allow(clippy::too_many_arguments)]
fn scan_grid(
    path: &Toolpath,
    cx: &VerifyContext,
    rest: &Rest,
    groups: &[Vec<(f64, f64, f64)>; 2],
    r: f64,
    kerf_tol: f64,
    grow: f64,
    chord_tol: f64,
    step: f64,
    grid: &SampleGrid,
    in_stock: &dyn Fn(Point2) -> bool,
    part_at: &dyn Fn(Point2) -> bool,
    hits: &mut [MoveHits],
    stats: &mut ReachStats,
) {
    let mut near: Vec<&Point2> = Vec::new();
    for (i, m) in path.moves.iter().enumerate() {
        if m.kind == MoveKind::Rapid {
            continue;
        }
        let pts = reach_points(m, chord_tol, step);
        let lean = m.axis.filter(|a| !is_upright(a));
        for g in 0..2 {
            for slot in 0..groups[g].len() {
                if (0..slot).any(|s| hits[i].groups[g][s] == Some(true)) {
                    break; // an earlier band of this group already named the part
                }
                if hits[i].groups[g][slot] == Some(true) {
                    continue;
                }
                let (above, band_r, band_len) = groups[g][slot];
                let Some(col) = band_column(lean, above, band_r, band_len, r) else {
                    continue;
                };
                let hit = scan_band(
                    m,
                    i,
                    &pts,
                    &col,
                    r,
                    kerf_tol,
                    grow,
                    cx.stock_top_z,
                    rest,
                    grid,
                    in_stock,
                    part_at,
                    &mut near,
                    stats,
                );
                if let Some(part) = hit {
                    let slot = &mut hits[i].groups[g][slot];
                    *slot = Some(slot.unwrap_or(false) || part);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn scan_band<'a>(
    m: &Move,
    i: usize,
    pts: &[(Point2, f64)],
    col: &Column,
    r: f64,
    kerf_tol: f64,
    grow: f64,
    stock_top: f64,
    rest: &Rest,
    grid: &'a SampleGrid,
    in_stock: &dyn Fn(Point2) -> bool,
    part_at: &dyn Fn(Point2) -> bool,
    near: &mut Vec<&'a Point2>,
    stats: &mut ReachStats,
) -> Option<bool> {
    let bottom = |z: f64| z + col.lo - col.dip;
    let rad = col.r_band + grow + 1e-9;
    let r2 = rad * rad;
    let kerf2 = (r + kerf_tol) * (r + kerf_tol);
    let mut hit = None;
    'worst: for &(p, z) in pts {
        let (upto, partial) = reach_cut(m, i, p, z);
        let h0 = bottom(z);
        if h0 >= stock_top {
            continue;
        }
        let pc = Point2::new(p.x + col.offx, p.y + col.offy);
        let tip = Point2::new(p.x, p.y);
        grid.near(pc, rad.abs(), near);
        for &q in near.iter() {
            stats.sample_tests += 1;
            if dist2_seg(*q, pc, pc) > r2 || dist2_seg(*q, tip, tip) <= kerf2 {
                continue;
            }
            if !in_stock(*q) {
                continue;
            }
            if h0 < rest.surface_before_partial(*q, upto, partial.as_ref().map(|c| &c[..])) {
                hit = Some(part_at(*q));
                if hit == Some(true) {
                    break 'worst;
                }
            }
        }
    }
    hit
}

#[allow(clippy::too_many_arguments)]
fn close_moves(
    path: &Toolpath,
    cx: &VerifyContext,
    rest: &Rest,
    groups: &[Vec<(f64, f64, f64)>; 2],
    r: f64,
    kerf_tol: f64,
    grow: f64,
    chord_tol: f64,
    step: f64,
    hits: &[MoveHits],
    warns: &mut Vec<Warning>,
    shanked: &mut Vec<usize>,
    shanked_part: &mut Vec<usize>,
) {
    for (i, m) in path.moves.iter().enumerate() {
        if m.kind == MoveKind::Rapid {
            continue;
        }
        let pts = reach_points(m, chord_tol, step);
        let lean = m.axis.filter(|a| !is_upright(a));
        let mut reported: Option<bool> = None;
        for g in 0..2 {
            let mut convicted: Option<bool> = None;
            for slot in 0..groups[g].len() {
                if convicted == Some(true) {
                    break;
                }
                let (above, band_r, band_len) = groups[g][slot];
                let Some(col) = band_column(lean, above, band_r, band_len, r) else {
                    continue;
                };
                let mut hit = hits[i].groups[g][slot];
                // The overhang backstop adds a stock conviction only where
                // no sample of any plane hit. It does not depend on the grid.
                if hit.is_none()
                    && pts.iter().any(|&(p, z)| {
                        let (upto, partial) = reach_cut(m, i, p, z);
                        let (pc, h0) = (
                            Point2::new(p.x + col.offx, p.y + col.offy),
                            z + col.lo - col.dip,
                        );
                        h0 < cx.stock_top_z
                            && rest.hidden_in_annulus(
                                pc,
                                p,
                                r + kerf_tol,
                                col.r_band + grow,
                                h0,
                                (upto, partial.as_ref().map(|c| &c[..])),
                            )
                    })
                {
                    hit = Some(false);
                }
                if let Some(part) = hit {
                    convicted = Some(convicted.unwrap_or(false) || part);
                }
            }
            if let Some(part) = convicted {
                shanked.push(i);
                if part {
                    shanked_part.push(i);
                }
                if reported != Some(part) {
                    reported = Some(part);
                    warns.push(Warning::ShankHit { at: i, part });
                }
            }
        }
    }
}
