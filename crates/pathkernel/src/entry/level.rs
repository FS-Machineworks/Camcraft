//! The entry in its level (#4300): a lead in the plane crosses no cut, no
//! stay-down link and no lead of the level, and the swath of the cuts and
//! links already made at the depth of the level is a cleared column. Each
//! move of the level is a feed at one depth, so a proper crossing of two
//! of them is the verifier's crossing law. The tool disc that walks a cut
//! at the depth of the level takes all the stock above that depth under
//! it, so a descent whose whole disc stays in that swath meets no stock.
//! Provenance: the proper crossing of two segments as in O'Rourke,
//! "Computational Geometry in C" (2nd ed., 1998), ch. 1, through
//! `camcraft_geometry::geo2d::segments_cross`; the swept disc of the cutter
//! as in Held (1991). No vendor material consulted.

use super::proof::Entry;
use super::room::{geo, path_of};
use crate::link::Level;
use crate::region::KernelRegion;
use crate::verdict::{Refusal, Stage, Verdict};
use crate::{Point2, Region};
use camcraft_geometry::geo2d::segments_cross;

/// Refusal reason: a lead that crosses another move of its level.
pub const LEAD_CROSSES: &str = "a lead must not cross a cut, a link or a lead of its level";

/// A path of the level at its depth, with its bounds.
#[derive(Clone, Debug)]
pub struct Move {
    pts: Vec<Point2>,
    lo: Point2,
    hi: Point2,
}

impl Move {
    fn of(pts: Vec<Point2>) -> Self {
        let lo = pts.iter().fold(Point2::new(f64::INFINITY, f64::INFINITY), |m, p| Point2::new(m.x.min(p.x), m.y.min(p.y)));
        let hi = pts.iter().fold(Point2::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| Point2::new(m.x.max(p.x), m.y.max(p.y)));
        Self { pts, lo, hi }
    }
    /// True when the segment `a`-`b` crosses this path properly. A touch or
    /// a shared end is no crossing: a lead ends on the start of its cut.
    fn crossed_by(&self, a: Point2, b: Point2) -> bool {
        let off = a.x.min(b.x) > self.hi.x || a.x.max(b.x) < self.lo.x || a.y.min(b.y) > self.hi.y || a.y.max(b.y) < self.lo.y;
        !off && self.pts.windows(2).any(|w| segments_cross(a, b, w[0], w[1]))
    }
}

/// The moves of `level` at its depth: the cuts made, the cuts planned and
/// the stay-down paths and leads before the entry.
pub(super) fn moves(level: Level<'_>) -> Vec<Move> {
    let cuts = level.made().iter().chain(level.planned()).map(path_of);
    cuts.chain(level.links().iter().cloned()).filter(|p| p.len() >= 2).map(Move::of).collect()
}

/// True when a segment of `path` crosses one of `moves`.
pub(super) fn crosses(moves: &[Move], path: &[Point2]) -> bool {
    path.windows(2).any(|w| moves.iter().any(|m| m.crossed_by(w[0], w[1])))
}

/// The cleared area of the level: `cleared`, with the swath of the tool
/// disc along each cut made and each stay-down path and lead of `level`.
pub(super) fn cleared_of(cleared: &Region, r: &KernelRegion, level: Level<'_>) -> Result<Region, Refusal> {
    let Some(p) = r.planar() else {
        return Ok(cleared.clone());
    };
    let paths: Vec<Vec<Point2>> = level.made().iter().map(path_of).chain(level.links().iter().cloned()).filter(|q| !q.is_empty()).collect();
    if paths.is_empty() {
        return Ok(cleared.clone());
    }
    let swath = geo(Region::sweep(&paths, p.tool().radius()))?;
    if cleared.is_empty() { Ok(swath) } else { geo(cleared.union(&swath)) }
}

/// The lead of `e` in the plane, if it has one: the caller adds it to the
/// paths of the level, so that a later link or lead does not cross it.
#[must_use]
pub fn lead_path(e: &Entry) -> Option<Vec<Point2>> {
    e.lead().map(|l| l.pts().iter().map(|q| q.at()).collect())
}

/// `v` when the lead of its entry crosses no move of `level`, else the
/// refusal [`LEAD_CROSSES`] at the start of the lead. A planner that does
/// not read the level is held to the law this way.
pub(super) fn checked(v: Verdict<Entry>, level: Level<'_>) -> Result<Verdict<Entry>, Refusal> {
    let lead = v.out().and_then(lead_path);
    match lead {
        Some(path) if crosses(&moves(level), &path) => {
            let at = path.first().copied().unwrap_or(Point2::new(0.0, 0.0));
            Err(Refusal::new(Stage::Entry, LEAD_CROSSES).at(at))
        }
        _ => Ok(v),
    }
}
