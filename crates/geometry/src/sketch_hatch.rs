//! Which closed chains of a sketch stand in the boundary of a skipped HATCH that no chain draws
//! (#10168). The nesting does not know such an outline, so the role of those chains is not sure.
//!
//! Provenance: our own design over this crate's sketch chains. The containment test is the winding
//! number, and the distances are those of a point from a line segment (elementary plane geometry).
//!
//! Contract. The answer errs to the question: a chain that crosses such a boundary, a boundary that
//! could not be read and a drawing above the work limit all give a doubt. A chain that stands
//! wholly outside a boundary, or round it, gets none from it.

use crate::drawing::{Entity2D, HatchVertex, ImportSummary, MAX_HATCH_VERTICES, SkippedHatch};
use crate::dxf::bulge_segment;
use crate::geo2d::Point2;
use crate::sketch_chains::{ChainId, SketchChainRef, SketchChains};
use std::collections::BTreeMap;

/// The comparisons that one drawing may spend.
const WORK: usize = 300_000_000;

/// Why the role of a closed chain is not sure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HatchDoubt {
    /// The index of the hatch in the import summary.
    pub hatch: usize,
    pub why: HatchFault,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HatchFault {
    /// The chain is in a boundary path that no chain draws. The extents of that path, in mm.
    Undrawn { lo: Point2, hi: Point2 },
    /// The boundary could not be read.
    Unread,
    /// The drawing is too large to compare its hatches with its chains.
    TooComplex,
}

/// The pieces of a closed path; `None` when one of them is not usable.
fn pieces(path: &[HatchVertex]) -> Option<Vec<Entity2D>> {
    let next = |i: usize| path.get(i + 1).or(path.first());
    let piece = |(i, v): (usize, &HatchVertex)| bulge_segment(v.at, next(i)?.at, v.bulge);
    if path.len() < 2 { None } else { path.iter().enumerate().map(piece).collect() }
}

/// Whether `hatches` can be stored: stored ones are untrusted, just like the counts of a summary.
pub(crate) fn usable(hatches: &[SkippedHatch]) -> bool {
    let cost = hatches.iter().fold(0_usize, |sum, h| sum.saturating_add(h.cost()));
    // One more than the limit: the reader adds one unread boundary for all that had no room.
    cost <= MAX_HATCH_VERTICES + 1 && hatches.iter().flat_map(|h| h.paths.iter().flatten()).all(|path| pieces(path).is_some())
}

/// `summary` with the lengths of its hatches times `k`. A path that leaves the coordinate range
/// makes its hatch unread.
pub(crate) fn scaled(mut summary: ImportSummary, k: f64) -> ImportSummary {
    for hatch in &mut summary.hatches {
        for v in hatch.paths.iter_mut().flatten().flatten() {
            v.at = Point2::new(v.at.x * k, v.at.y * k);
        }
        if hatch.paths.iter().flatten().any(|path| pieces(path).is_none()) {
            hatch.paths = None;
        }
    }
    summary
}

/// A closed polygon with its extents.
struct Ring {
    points: Vec<Point2>,
    lo: Point2,
    hi: Point2,
    /// How far the polygon can stand from its curve.
    error: f64,
}

impl Ring {
    fn new(points: Vec<Point2>, error: f64) -> Option<Ring> {
        let first = *points.first()?;
        let (lo, hi) = points.iter().fold((first, first), |(lo, hi), p| {
            (Point2::new(lo.x.min(p.x), lo.y.min(p.y)), Point2::new(hi.x.max(p.x), hi.y.max(p.y)))
        });
        Some(Ring { points, lo, hi, error })
    }

    /// The polygon of a boundary path, with a sagitta of at most `sag`.
    fn of_path(path: &[HatchVertex], sag: f64) -> Option<Ring> {
        let mut points = Vec::new();
        for (piece, v) in pieces(path)?.iter().zip(path) {
            points.push(v.at);
            if let Entity2D::Arc { center, radius, start_angle, sweep_angle } = *piece {
                let step = 2.0 * (1.0 - (sag / radius).min(0.5)).acos();
                let steps = (sweep_angle.abs() / step.max(1e-4)).ceil().clamp(4.0, 4096.0) as usize;
                points.extend((1..steps).map(|k| {
                    let a = start_angle + sweep_angle * k as f64 / steps as f64;
                    Point2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
                }));
            }
        }
        Ring::new(points, sag)
    }

    fn edges(&self) -> impl Iterator<Item = (Point2, Point2)> {
        self.points.iter().copied().zip(self.points.iter().copied().cycle().skip(1))
    }

    fn distance(&self, p: Point2) -> f64 {
        self.edges().map(|e| distance(p, e)).fold(f64::INFINITY, f64::min)
    }

    /// Whether the path winds round `p`.
    fn holds(&self, p: Point2) -> bool {
        let winding = self.edges().fold(0_i64, |n, (a, b)| {
            let left = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
            match (a.y <= p.y, b.y <= p.y) {
                (true, false) if left > 0.0 => n + 1,
                (false, true) if left < 0.0 => n - 1,
                _ => n,
            }
        });
        winding != 0
    }

    /// The two polygons have the same course within `tol`.
    fn same(&self, other: &Ring, tol: f64) -> bool {
        self.points.iter().all(|p| other.distance(*p) <= tol) && other.points.iter().all(|p| self.distance(*p) <= tol)
    }

    /// Some part of the edge `a`-`b` is in this polygon, and deeper than `tol`.
    fn takes(&self, (a, b): (Point2, Point2), tol: f64) -> bool {
        let mut cuts = vec![0.0, 1.0];
        cuts.extend(self.edges().filter_map(|e| crossing((a, b), e)));
        cuts.sort_by(f64::total_cmp);
        let at = |t: f64| Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        cuts.windows(2).any(|w| {
            let on = |k: u32| at(w[0] + (w[1] - w[0]) * f64::from(k) / 8.0);
            w[1] > w[0] && (0..=8).any(|k| self.distance(on(k)) > tol && self.holds(on(k)))
        })
    }
}

fn distance(p: Point2, (a, b): (Point2, Point2)) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let square = dx * dx + dy * dy;
    let t = if square > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / square).clamp(0.0, 1.0) } else { 0.0 };
    (a.x + t * dx - p.x).hypot(a.y + t * dy - p.y)
}

/// Where the edge `e` meets the edge `with`, as a part of `e`.
fn crossing((a, b): (Point2, Point2), (c, d): (Point2, Point2)) -> Option<f64> {
    let (ux, uy, vx, vy) = (b.x - a.x, b.y - a.y, d.x - c.x, d.y - c.y);
    let cross = ux * vy - uy * vx;
    let (t, s) = (((c.x - a.x) * vy - (c.y - a.y) * vx) / cross, ((c.x - a.x) * uy - (c.y - a.y) * ux) / cross);
    // Parallel edges give no finite value.
    ((0.0..=1.0).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&s)).then_some(t)
}

fn apart(a: (Point2, Point2), b: (Point2, Point2), by: f64) -> bool {
    a.1.x + by < b.0.x || b.1.x + by < a.0.x || a.1.y + by < b.0.y || b.1.y + by < a.0.y
}

/// The work that is left; `None` when the drawing went past the limit.
struct Work(usize);

impl Work {
    fn spend(&mut self, a: usize, b: usize) -> Option<()> {
        self.0 = self.0.checked_sub(a.checked_mul(b)?)?;
        Some(())
    }
}

/// The doubt of each closed chain that has one.
pub(crate) fn doubts(hatches: &[SkippedHatch], chains: &SketchChains, join: f64) -> BTreeMap<ChainId, HatchDoubt> {
    let mut out = BTreeMap::new();
    if hatches.is_empty() {
        return out;
    }
    let ring = |c| {
        let c = SketchChainRef::Closed(c);
        Some((c.id(), Ring::new(c.sample(join), c.chord_error(join))?))
    };
    let rings: Vec<(ChainId, Ring)> = chains.closed.iter().filter_map(ring).collect();
    let mut work = Work(WORK);
    let mut rest = None;
    for (hatch, h) in hatches.iter().enumerate() {
        let done = h.paths.as_ref().map(|paths| paths.iter().try_for_each(|path| compare(path, hatch, &rings, join, &mut work, &mut out)));
        match done {
            Some(Some(())) => {}
            // Every chain without a named place gets this one.
            Some(None) => {
                rest = Some(HatchDoubt { hatch, why: HatchFault::TooComplex });
                break;
            }
            None => rest = rest.or(Some(HatchDoubt { hatch, why: HatchFault::Unread })),
        }
    }
    if let Some(doubt) = rest {
        for chain in &chains.closed {
            out.entry(chain.id).or_insert(doubt);
        }
    }
    out
}

/// Give a doubt to each ring that stands in `path`, when no ring draws that path.
fn compare(path: &[HatchVertex], hatch: usize, rings: &[(ChainId, Ring)], join: f64, work: &mut Work, out: &mut BTreeMap<ChainId, HatchDoubt>) -> Option<()> {
    let edge = Ring::of_path(path, join / 4.0)?;
    let size = edge.points.len();
    let extents = (edge.lo, edge.hi);
    work.spend(rings.len(), 2)?;
    let near = |a: Point2, b: Point2, tol: f64| (a.x - b.x).abs() <= tol && (a.y - b.y).abs() <= tol;
    for (_, ring) in rings {
        let tol = join + ring.error + edge.error;
        if near(ring.lo, edge.lo, tol) && near(ring.hi, edge.hi, tol) {
            work.spend(2 * ring.points.len(), size)?;
            if ring.same(&edge, tol) {
                return Some(());
            }
        }
    }
    for (id, ring) in rings {
        let tol = join + ring.error + edge.error;
        if out.contains_key(id) || apart((ring.lo, ring.hi), extents, 0.0) {
            continue;
        }
        work.spend(ring.points.len(), 1)?;
        for (a, b) in ring.edges() {
            let around = (Point2::new(a.x.min(b.x), a.y.min(b.y)), Point2::new(a.x.max(b.x), a.y.max(b.y)));
            if apart(around, extents, 0.0) {
                continue;
            }
            work.spend(20, size)?;
            if edge.takes((a, b), tol) {
                out.insert(*id, HatchDoubt { hatch, why: HatchFault::Undrawn { lo: edge.lo, hi: edge.hi } });
                break;
            }
        }
    }
    Some(())
}
