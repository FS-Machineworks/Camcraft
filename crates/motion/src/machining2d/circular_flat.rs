//! The flat Circular's level-major walk (#3755) and tangent arc links (#5872):
//! all rings of one level are one walk at depth, linked ring to ring and from
//! helix entry to first ring by tangent circular arcs that stay monotonically
//! inside the ring band and obey the ring law of `ring_links`.
//!
//! Provenance: our own law (the maintainer's rule in #3741 and #5872) and
//! elementary Euclidean circle tangency; no vendor material consulted.

use std::f64::consts::PI;

use crate::cl::{MoveKind, PathBuilder, lattice};
use crate::entry::chord_hits_plan;
use crate::geo2d::{Point2, Region};
use crate::geometry::Point3;
use crate::links::{TOO_LONG, helix_turns};
use crate::plunge_law;
use crate::ring_zig::MIN_ARC_CHORD;

use super::super::arcs::ARC_FIT_TOL;
use super::super::descent::{Cuts, Hel};
use super::super::face::GenError;
use super::super::levels::{Cert, Motion, run_level_walks};
use super::super::ring_links::{
    CROSSES_CUT, CUTS_PART, HITS_FIXTURE, NO_AREA, RingLinks, SWATH, UNCUT_STOCK,
};
use super::super::{PASS_START_NOTE, PassStart};
use super::{CircularParams, ring_chords, ring_levels, ring_loop, ring_walk};

/// Analytic cutter-center disk geometry carried by flat Circular's `RingLinks`
/// so ring-to-ring links and helix entries join every ring tangentially (#5872).
#[derive(Clone, Copy)]
pub(in super::super) struct CircularDisk {
    pub center: Point2,
    pub radius: f64,
    pub climb: bool,
    pub stepover: f64,
    pub inside_out: bool,
    pub rings: usize,
}

/// Walk the rings `0..=last` of the flat disk level by level. Each level
/// has one entry, on the first ring of the order; each next ring starts
/// on the opposite ray (+X, -X, +X, ...) and is reached by a tangent
/// half-circle arc in the cut plane. A link that the ring law cannot prove
/// lifts, and the tally names the reason on the path.
pub(super) fn walk(
    b: &mut PathBuilder,
    p: &CircularParams,
    rc: f64,
    last: usize,
    room: Option<&Region>,
    motion: Motion,
) -> Result<(), GenError> {
    let forced = p.pass_start != PassStart::Auto;
    // A flat ring's ladder reads neither its index nor its radius.
    let zs = ring_levels(p, 0, rc).map_err(|e| e.with_ghost_moves(b.moves()))?;
    let (mut passes, mut runs) = (Vec::new(), Vec::new());
    for index in 0..=last {
        let k = if p.pass_start == PassStart::Inside { last - index } else { index };
        let rho = rc - p.stepover * k as f64;
        if rho <= 0.0 {
            continue;
        }
        // #5872: alternate the start ray (+X, -X, +X, ...) by emitted ring
        // order so consecutive rings connect by a tangent half-circle arc.
        let phase = if passes.len().is_multiple_of(2) {
            0
        } else {
            ring_chords(rho, ARC_FIT_TOL) / 2
        };
        let ring = ring_loop(p.center, rho, p.climb, phase);
        runs.push(ring_walk(p.center, &ring, p.climb));
        passes.push(ring);
    }
    if zs.is_empty() || passes.is_empty() {
        return Ok(());
    }
    let cert = room.map(Cert::Region);
    if forced {
        if cert.is_none() {
            return Err(GenError::Invalid("cannot certify the circular entry region".into()).with_ghost_moves(b.moves()));
        }
        b.note_once(&format!("{PASS_START_NOTE} {}: the first ring can cut the full tool width in solid stock", p.pass_start.label()));
    }
    let mut links = RingLinks::new(None, p.tool_diameter * 0.5, None).map_err(|e| e.with_ghost_moves(b.moves()))?;
    links.circular = Some(CircularDisk {
        center: p.center,
        radius: rc,
        climb: p.climb,
        stepover: p.stepover,
        inside_out: p.pass_start == PassStart::Inside,
        rings: passes.len(),
    });
    let motion = motion.with_ring_links(Some(links));
    run_level_walks(b, &passes, &zs, &motion, Some(&runs), cert.as_ref(), cert.as_ref());
    Ok(())
}

/// Link consecutive flat Circular rings on opposite rays of `disk.center` by a
/// tangent half-circle arc of radius `(r1 + r2) / 2`, proved under the ring
/// law (`within_stay_down`, certified disk, no crossing of prior level links,
/// and cleared-column swath check).
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn ring_link(
    b: &mut PathBuilder,
    rl: &RingLinks,
    m: &Motion,
    cert: Option<&Cert<'_>>,
    passes: &[Vec<Point2>],
    level_cuts: &[Vec<Point2>],
    e: Point2,
    z: f64,
) -> Result<Vec<Point2>, &'static str> {
    let Some(disk) = rl.circular else {
        return super::super::ring_links::link(b, rl, m, cert, &[passes, level_cuts], e, z);
    };
    let cur = b.at();
    let at = Point2::new(cur.x, cur.y);
    if at == e {
        return Ok(vec![at, e]);
    }
    let chord = dist(at, e);
    if chord < MIN_ARC_CHORD {
        return super::super::ring_links::link(b, rl, m, cert, &[passes, level_cuts], e, z);
    }
    let r_arc = 0.5 * chord;
    if !m.links.within_stay_down(PI * r_arc) {
        return Err(TOO_LONG);
    }
    let r = m.tool_r();
    if cert.is_none() || r <= 0.0 {
        return Err(NO_AREA);
    }
    let arc_c = Point2::new(0.5 * (at.x + e.x), 0.5 * (at.y + e.y));
    let pts = half_arc_samples(at, e, arc_c, disk.climb, (0.25 * r).min(0.25 * r_arc));
    if rl.fixtures.as_ref().is_some_and(|f| pts.iter().any(|&q| f.contains(q))) {
        return Err(HITS_FIXTURE);
    }
    if !pts.iter().all(|&q| dist(q, disk.center) <= disk.radius + 1e-6) {
        return Err(CUTS_PART);
    }
    if pts.windows(2).any(|w| chord_hits_plan(w[0], w[1], level_cuts)) {
        return Err(CROSSES_CUT);
    }
    let reach = r * SWATH / (1.0 - plunge_law::CORE);
    if !pts
        .iter()
        .all(|&q| rl.in_air(q) || plunge_law::column_cleared(b.moves(), q, z, reach))
    {
        return Err(UNCUT_STOCK);
    }
    b.push_arc(MoveKind::Feed, Point3::new(e.x, e.y, z), Some(m.feed), arc_c, disk.climb);
    Ok(pts)
}

/// Plan a helix entry inside flat Circular's cutter-center disk that joins the
/// ring start `e` tangentially (zero corner, zero reversal, zero crossing).
pub(in super::super) fn plan_helix(
    disk: &CircularDisk,
    e: Point2,
    z: f64,
    from: f64,
    pitch_of: impl Fn(f64) -> f64,
    m: &Motion,
) -> Result<Hel, &'static str> {
    let (dx, dy) = (e.x - disk.center.x, e.y - disk.center.y);
    let rho = dx.hypot(dy);
    if !(rho.is_finite() && rho > 1e-12) {
        return Err("the widened disc fits nowhere at this level");
    }
    let (ux, uy) = (dx / rho, dy / rho);
    let helix_ccw = !m.links.approach.helix_cw;
    let ring_ccw = disk.climb;
    let same_sense = helix_ccw == ring_ccw;
    let mut why = "the widened disc fits nowhere at this level";

    for r in m.links.approach.helix_radii(m.helix_radius) {
        let Some(turns) = helix_turns(from - z, r, pitch_of(r)) else {
            why = "the helix pitch asks too many turns";
            continue;
        };
        if r + 1e-3 > disk.radius || 2.0 * r < MIN_ARC_CHORD {
            why = "the widened disc fits nowhere at this level";
            continue;
        }
        if same_sense {
            // Direct tangent helix ending on `e` (works for both r <= rho and r > rho
            // whenever 2*r - rho <= rc).
            let c = Point2::new(lattice(e.x - r * ux), lattice(e.y - r * uy));
            if helix_fits_disk(e, c, disk.center, disk.radius) {
                return Ok(Hel { start: e, center: c, turns, r, from, link_arc: None });
            }
            // Concentric fallback when 2*r - rho > rc: ends on the opposite ray
            // and joins `e` via a tangent half-circle only when the band
            // [min(r, rho), max(r, rho)] crosses no adjacent ring.
            let clear_of_rings = disk.rings <= 1
                || if disk.inside_out {
                    r <= rho + disk.stepover + 1e-9
                } else {
                    r >= rho - disk.stepover - 1e-9
                };
            if clear_of_rings {
                let start = Point2::new(disk.center.x - r * ux, disk.center.y - r * uy);
                let c = Point2::new(lattice(disk.center.x), lattice(disk.center.y));
                let arc_c = Point2::new(0.5 * (start.x + e.x), 0.5 * (start.y + e.y));
                if helix_fits_disk(start, c, disk.center, disk.radius) && dist(start, e) >= MIN_ARC_CHORD {
                    return Ok(Hel {
                        start,
                        center: c,
                        turns,
                        r,
                        from,
                        link_arc: Some((arc_c, ring_ccw)),
                    });
                }
            }
        } else {
            // Opposite sense: externally tangent helix at `e + r*u` matches the
            // ring tangent directly at `e` whenever `rho + 2*r <= rc`.
            let c = Point2::new(lattice(e.x + r * ux), lattice(e.y + r * uy));
            if helix_fits_disk(e, c, disk.center, disk.radius) {
                return Ok(Hel { start: e, center: c, turns, r, from, link_arc: None });
            }
            // Opposite sense inside the rim: place the helix internally tangent
            // at `r_in < rho`, then connect `p_h -> e` by a `ring_ccw` S-turn
            // half-circle tangent to both the helix and the ring.
            let hi = rho - MIN_ARC_CHORD;
            let helix_lo = 2.0 * r - disk.radius + 1e-5;
            let lo = if !disk.inside_out && disk.rings > 1 {
                helix_lo.max((rho - disk.stepover).max(0.0))
            } else {
                let mono = helix_lo.max(0.0);
                if mono <= hi { mono } else { helix_lo.max(-rho + MIN_ARC_CHORD) }
            };
            if lo <= hi {
                let target = rho - (0.5 * disk.stepover).min(r);
                let r_in = target.clamp(lo, hi);
                let p_h = Point2::new(disk.center.x + r_in * ux, disk.center.y + r_in * uy);
                let c = Point2::new(lattice(p_h.x - r * ux), lattice(p_h.y - r * uy));
                let arc_c = Point2::new(0.5 * (p_h.x + e.x), 0.5 * (p_h.y + e.y));
                if helix_fits_disk(p_h, c, disk.center, disk.radius) && dist(p_h, e) >= MIN_ARC_CHORD {
                    return Ok(Hel {
                        start: p_h,
                        center: c,
                        turns,
                        r,
                        from,
                        link_arc: Some((arc_c, ring_ccw)),
                    });
                }
            }
        }
        why = "no helix fits inside this ring with a chord long enough to post";
    }
    Err(why)
}

/// Post a planned tangent half-circle link arc from a flat Circular helix end
/// `start` to ring start `e` at depth `z`, returning its sampled polyline for
/// level keep-down crossing checks.
pub(in super::super) fn push_helix_link(
    b: &mut PathBuilder,
    start: Point2,
    e: Point2,
    arc_c: Point2,
    arc_ccw: bool,
    z: f64,
    feed: f64,
) -> Cuts {
    b.push_arc(MoveKind::Feed, Point3::new(e.x, e.y, z), Some(feed), arc_c, arc_ccw);
    vec![half_arc_samples(start, e, arc_c, arc_ccw, (0.25 * dist(start, e)).max(0.05))]
}

/// Check that the lattice-snapped half-turns of a helix about `center` starting
/// at `start` clear [`MIN_ARC_CHORD`] and stay wholly inside the disk `(axis, rc)`.
fn helix_fits_disk(start: Point2, center: Point2, axis: Point2, rc: f64) -> bool {
    let far = Point2::new(lattice(2.0 * center.x - start.x), lattice(2.0 * center.y - start.y));
    let near = Point2::new(lattice(start.x), lattice(start.y));
    if ![start, near].iter().all(|&p| dist(p, far) >= MIN_ARC_CHORD) {
        return false;
    }
    let orbit = [start, near, far].iter().map(|&p| dist(p, center)).fold(0.0, f64::max);
    dist(center, axis) + orbit <= rc + 1e-6
}

/// Sample points along the half-circle arc from `from` to `to` about `center`
/// in sense `ccw`, keeping exact endpoints and interior points strictly on the
/// arc's half-plane.
fn half_arc_samples(from: Point2, to: Point2, center: Point2, ccw: bool, step: f64) -> Vec<Point2> {
    let (rx, ry) = (from.x - center.x, from.y - center.y);
    let r = rx.hypot(ry);
    if !(r.is_finite() && r > 1e-12) {
        return vec![from, to];
    }
    let (ux, uy) = (rx / r, ry / r);
    let (px, py) = if ccw { (-uy, ux) } else { (uy, -ux) };
    let n = ((PI * r) / step.max(1e-3)).ceil().clamp(16.0, 4096.0) as usize;
    let mut out = Vec::with_capacity(n + 1);
    out.push(from);
    for k in 1..n {
        let (s, c) = (PI * k as f64 / n as f64).sin_cos();
        out.push(Point2::new(
            center.x + r * (c * ux + s * px),
            center.y + r * (c * uy + s * py),
        ));
    }
    out.push(to);
    out
}

fn dist(a: Point2, b: Point2) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}
