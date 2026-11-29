//! #4634: the old-against-new move comparison at the motion level. The
//! rings that a toolpath cuts are read back from its moves, as pathkernel
//! curves: a closed ring is a run of level feeds that comes back to its
//! start, and its exact circle is a ring of arc moves about one centre.
//! Each ring of the old planner must have its partner in the kernel's
//! path, with the same form (the closed flag and the exact circle, through
//! `kit_geo::form_gap` of PR #4633), the same direction, its arcs cut as
//! arcs, and its place within `TOL` (the Hausdorff gap read at the
//! vertices, and the depth). The readings tables (`laws_pockets`,
//! `k6_pocket`) do not see a lost closing move or an arc cut as chords.
//! Provenance: our own design record (#4024, L7 "a move that migrates
//! keeps its output"); no vendor material consulted.

use camcraft_motion::cl::{Move, MoveKind, Toolpath};
use camcraft_motion::pathkernel::guide::{Circle, Curve, Family};
use camcraft_motion::pathkernel::{PlanePoint, Point2};

use super::kit_geo::{curve_gap, dist, form_gap};

/// The place gap that the old and the new ring can have.
pub const TOL: f64 = 0.01;
/// The place gap (mm) up to which an old ring and its kernel partner are
/// one ring, whose directions compare: half the ring step of the cases.
pub const SAME_RING: f64 = 1.0;
/// Two points nearer than this are one point; a level move climbs less.
const NEAR: f64 = 1e-3;

/// A ring or an open piece of a toolpath, read back from its moves.
pub struct Piece {
    pub curve: Curve,
    /// The count of arc moves in the piece.
    pub arcs: usize,
    /// The index range of its moves in the toolpath.
    pub moves: std::ops::Range<usize>,
}

fn level_feed(m: &Move) -> bool {
    m.kind == MoveKind::Feed && (m.to.z - m.from.z).abs() <= 1e-6
}

fn from_xy(m: &Move) -> Point2 {
    Point2::new(m.from.x, m.from.y)
}

fn to_xy(m: &Move) -> Point2 {
    Point2::new(m.to.x, m.to.y)
}

/// The points inside the arc move `m` about `c`, one at each 10 degrees
/// at most, so that the place gap reads the arc and not its chord.
fn arc_points(m: &Move, c: Point2) -> Vec<Point2> {
    let (f, t) = (from_xy(m), to_xy(m));
    let (a0, a1) = ((f.y - c.y).atan2(f.x - c.x), (t.y - c.y).atan2(t.x - c.x));
    let ccw = m.arc.is_some_and(|a| a.ccw);
    let mut sweep = a1 - a0;
    if ccw && sweep <= 0.0 {
        sweep += std::f64::consts::TAU;
    } else if !ccw && sweep >= 0.0 {
        sweep -= std::f64::consts::TAU;
    }
    let r = dist(f, c);
    let n = (sweep.abs() / 10f64.to_radians()).ceil().max(2.0) as u32;
    (1..n)
        .map(|k| {
            let a = a0 + sweep * f64::from(k) / f64::from(n);
            Point2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

/// The piece of the moves `run` of `path`: their points (an arc gives its
/// inner points too), closed when `closed` (the end point is the start).
fn piece(path: &Toolpath, run: std::ops::Range<usize>, closed: bool) -> Option<Piece> {
    let ms = &path.moves[run.clone()];
    let first = ms.first()?;
    let z = first.from.z;
    let mut pts = vec![from_xy(first)];
    for m in ms {
        if let Some(a) = m.arc {
            pts.extend(arc_points(m, a.center));
        }
        pts.push(to_xy(m));
    }
    if closed {
        pts.pop();
    }
    let arcs = ms.iter().filter(|m| m.arc.is_some()).count();
    let circle = ms.first().and_then(|m| m.arc).filter(|_| closed && arcs == ms.len()).and_then(|a| {
        let r = dist(from_xy(first), a.center);
        let one = ms.iter().all(|m| m.arc.is_some_and(|b| dist(b.center, a.center) <= NEAR) && (dist(to_xy(m), a.center) - r).abs() <= NEAR);
        one.then(|| Circle::new(a.center, r).ok()).flatten()
    });
    let pts: Vec<PlanePoint> = pts.into_iter().map(|p| PlanePoint::new(p, z)).collect::<Result<_, _>>().ok()?;
    let curve = Curve::new(pts, circle, closed, 0, Family::Ring).ok()?;
    Some(Piece { curve, arcs, moves: run })
}

/// The rings (closed) and the open pieces of `path`. A run is a chain of
/// level feeds; in a run, each first return to a point at least three
/// moves later closes a ring, and the moves between two rings (a lead, a
/// link at depth) are an open piece.
pub fn pieces(path: &Toolpath) -> (Vec<Piece>, Vec<Piece>) {
    let (mut rings, mut open) = (Vec::new(), Vec::new());
    let moves = &path.moves;
    let mut i = 0;
    while i < moves.len() {
        if !level_feed(&moves[i]) {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < moves.len() && level_feed(&moves[end]) && moves[end].from == moves[end - 1].to && (moves[end].from.z - moves[i].from.z).abs() <= 1e-6 {
            end += 1;
        }
        let mut free = i;
        let mut s = i;
        while s < end {
            let start = from_xy(&moves[s]);
            match (s + 2..end).find(|&j| dist(to_xy(&moves[j]), start) <= NEAR) {
                Some(j) => {
                    if free < s {
                        open.extend(piece(path, free..s, false));
                    }
                    rings.extend(piece(path, s..j + 1, true));
                    s = j + 1;
                    free = s;
                }
                None => s += 1,
            }
        }
        if free < end {
            open.extend(piece(path, free..end, false));
        }
        i = end;
    }
    (rings, open)
}

/// Twice the signed area of a closed curve (> 0 counter-clockwise).
fn area2(c: &Curve) -> f64 {
    let p = c.pts();
    (0..p.len()).map(|i| {
        let (a, b) = (p[i].at(), p[(i + 1) % p.len()].at());
        a.x * b.y - b.x * a.y
    }).sum()
}

fn depth(c: &Curve) -> f64 {
    c.pts().first().map_or(0.0, PlanePoint::depth)
}

/// The worst gap of the kernel path `new` against the old path `old`, and
/// where it is. Each old ring is matched to its nearest unused piece of
/// `new` at its depth (a ring, or an open piece when a closing move is
/// lost); then the form, the direction and the arcs of the pair count. A
/// ring of `new` with no old partner, or an old ring with none, is an
/// infinite gap.
pub fn move_gap(old: &Toolpath, new: &Toolpath) -> (f64, String) {
    let mut worst = (0.0, String::from("each ring"));
    for (g, what) in breaches(old, new) {
        if g > worst.0 {
            worst = (g, what);
        }
    }
    worst
}

/// Each gap of [`move_gap`], in the order of the old rings.
pub fn breaches(old: &Toolpath, new: &Toolpath) -> Vec<(f64, String)> {
    let (o, _) = pieces(old);
    let (nr, no) = pieces(new);
    let cand: Vec<&Piece> = nr.iter().chain(&no).collect();
    let mut used = vec![false; cand.len()];
    let mut out = Vec::new();
    let mut bad = |g: f64, what: String| out.push((g, what));
    for (i, a) in o.iter().enumerate() {
        let at = format!("old ring {i} (z {:.3}, moves {:?})", depth(&a.curve), a.moves);
        let near = cand
            .iter()
            .enumerate()
            .filter(|(j, b)| !used[*j] && (depth(&b.curve) - depth(&a.curve)).abs() <= NEAR)
            .map(|(j, b)| (curve_gap(&a.curve, &b.curve), j))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((g, j)) = near else {
            bad(f64::INFINITY, format!("{at}: the kernel cuts no ring there"));
            continue;
        };
        used[j] = true;
        let b = cand[j];
        match form_gap(&a.curve, &b.curve) {
            Err(what) => bad(f64::INFINITY, format!("{at}: {what}")),
            Ok(arc) => bad(g.max(arc), format!("{at}: the place")),
        }
        // The direction counts on a pair that is one ring (#4652): a pair
        // farther apart is two rings of two ring sets, a breach of the
        // place already, and their senses do not compare.
        if a.curve.closed() && b.curve.closed() && g <= SAME_RING && area2(&a.curve).signum() != area2(&b.curve).signum() {
            bad(f64::INFINITY, format!("{at}: the direction differs"));
        }
        if a.arcs > 0 && b.arcs == 0 {
            bad(f64::INFINITY, format!("{at}: the kernel cuts its {} arc(s) as chords", a.arcs));
        }
    }
    let more = nr.len().saturating_sub(used[..nr.len()].iter().filter(|u| **u).count());
    if more > 0 {
        bad(f64::INFINITY, format!("the kernel cuts {more} ring(s) that the old planner does not"));
    }
    out
}

/// One case of the comparison: its name, the material that the pocket
/// removes (the area of the pocket, or the stock less the part round a
/// part), the old path and the kernel's, and the cuts of the kernel's
/// first level plan, in order.
pub struct Case {
    pub name: String,
    pub cuts: Vec<camcraft_motion::pathkernel::guide::Curve>,
    pub material: camcraft_motion::geo2d::Region,
    pub old: Toolpath,
    pub new: Toolpath,
}

/// The old pocket and the kernel's, by name, for each case of #3752 whose
/// name `keep` takes (a case that the old planner refuses is left out).
fn cases(keep: impl Fn(&str) -> bool) -> Vec<(String, Toolpath, Toolpath)> {
    cases_with(keep, true).into_iter().map(|c| (c.name, c.old, c.new)).collect()
}

/// The cases of [`cases`], climb or conventional (`climb`).
pub fn cases_with(keep: impl Fn(&str) -> bool, climb: bool) -> Vec<Case> {
    use super::fixture::{band, parts, pocket_params, side, stock};
    use super::k6_pocket::{closed, island_pocket, square_pocket};
    use camcraft_motion::machining2d::{CornerRelief, PassStart, PocketStrategy, StartSide, pocket_kernel_plans, pocket_on_kernel, pocket_started_on};
    use camcraft_motion::pathkernel::plan::Step;
    let starts = [("Inside", PassStart::Inside), ("Outside", PassStart::Outside), ("Auto", PassStart::Auto)];
    type Area = (String, camcraft_motion::geo2d::Region, fn(PassStart) -> StartSide);
    let mut areas: Vec<Area> =
        vec![("square pocket".into(), square_pocket(), closed), ("pocket with an island".into(), island_pocket(), closed)];
    for (n, part) in parts() {
        areas.push((n.into(), band(&part), side));
    }
    let mut out = Vec::new();
    for (name, area, s) in &areas {
        let material = if s(PassStart::Auto).stock.is_some() { stock().intersect(area).expect("material") } else { area.clone() };
        for strategy in [PocketStrategy::Waterline, PocketStrategy::OffsetRings] {
            for (sname, start) in starts {
                let n = format!("{name} {strategy:?} {sname}");
                if !keep(&n) {
                    continue;
                }
                let mut p = pocket_params(strategy);
                p.climb = climb;
                let new = pocket_on_kernel(area, &p, &[], &s(start)).unwrap_or_else(|e| panic!("{n}: the kernel plans: {e}"));
                let Ok(old) = pocket_started_on(area, &p, &[], &CornerRelief::default(), &s(start)) else { continue };
                let plans = pocket_kernel_plans(area, &p, &[], &s(start)).unwrap_or_else(|e| panic!("{n}: the kernel plans: {e}"));
                let cuts = plans.levels.first().map_or_else(Vec::new, |(l, _, _)| {
                    l.plan.steps().iter().filter_map(|s| if let Step::Cut(c) = s { Some(c.curve().clone()) } else { None }).collect()
                });
                out.push(Case { name: n, cuts, material: material.clone(), old, new });
            }
        }
    }
    out
}

/// The old path of the one case `name`.
fn old_of(name: &str) -> Toolpath {
    cases(|n| n == name).pop().map(|c| c.1).unwrap_or_else(|| panic!("the case {name}"))
}

/// The cases where the kernel cuts the old planner's moves (#4634).
fn holds(n: &str) -> bool {
    n.starts_with("square pocket Waterline")
}

/// The gaps over `TOL` of each case, one line for each case: its worst gap
/// and the count of its breaches by kind.
fn read(cases: Vec<(String, Toolpath, Toolpath)>) -> Vec<String> {
    let kinds = ["closed flag", "exact circle", "direction", "chords", "no ring", "ring(s) that", "the place"];
    let mut bad = Vec::new();
    for (n, old, new) in cases {
        let (o, k) = (pieces(&old).0.len(), pieces(&new).0.len());
        let all = breaches(&old, &new);
        let (g, at) = move_gap(&old, &new);
        let count: Vec<String> = kinds
            .iter()
            .map(|w| (w, all.iter().filter(|b| b.0 > TOL && b.1.contains(w)).count()))
            .filter(|(_, c)| *c > 0)
            .map(|(w, c)| format!("{w} {c}"))
            .collect();
        eprintln!("{n}: rings old {o} kernel {k}, worst {g:.4} at {at}; {}", count.join(", "));
        if g > TOL {
            bad.push(format!("{n}: {g:.4} at {at}"));
        }
    }
    bad
}

#[test]
fn the_move_gap_of_an_old_pocket_with_itself_is_zero() {
    let old = old_of("pocket with an island Waterline Inside");
    let (rings, _) = pieces(&old);
    assert!(rings.len() > 2, "the old pocket cuts rings: {}", rings.len());
    assert!(rings.iter().any(|r| r.arcs > 0), "the old pocket cuts arcs round the island");
    assert_eq!(move_gap(&old, &old).0, 0.0);
}

#[test]
fn an_opened_loop_breaks_the_move_comparison() {
    // The rings of the square pocket have straight sides: without its
    // closing move a ring keeps its points, and only the form breaks.
    let old = old_of("square pocket Waterline Inside");
    let (rings, _) = pieces(&old);
    let mut open = old.clone();
    open.moves.remove(rings[0].moves.end - 1);
    let (g, at) = move_gap(&old, &open);
    assert!(g.is_infinite() && at.contains("closed flag"), "{g} at {at}");
}

#[test]
fn a_chorded_arc_breaks_the_move_comparison() {
    let old = old_of("pocket with an island Waterline Inside");
    let (rings, _) = pieces(&old);
    let ring = rings.iter().find(|r| r.arcs > 0).expect("a ring with arcs");
    let mut chords = old.clone();
    for m in &mut chords.moves[ring.moves.clone()] {
        m.arc = None;
    }
    let (g, at) = move_gap(&old, &chords);
    assert!(g.is_infinite() && (at.contains("chords") || at.contains("exact circle")), "{g} at {at}");
}

#[test]
fn the_kernel_waterline_square_pocket_cuts_the_moves_of_the_old_planner() {
    let c = cases(holds);
    assert_eq!(c.len(), 3, "Inside, Outside and Auto");
    let bad = read(c);
    assert!(bad.is_empty(), "the kernel's moves differ from the old planner's:\n{}", bad.join("\n"));
}

#[test]
#[ignore = "known-fail #4648 | kernel_laws | move_compare::the_kernel_pocket_cuts_the_moves_of_the_old_planner | the kernel's moves differ from the old planner's:"]
fn the_kernel_pocket_cuts_the_moves_of_the_old_planner() {
    let bad = read(cases(|n| !holds(n)));
    // known-fail-assert
    assert!(bad.is_empty(), "the kernel's moves differ from the old planner's:\n{}", bad.join("\n"));
}
