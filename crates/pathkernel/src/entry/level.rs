//! The exit lead-out and the descent in their level (#4629): in the plane,
//! an exit lead-out arc and each stretch of a descent at the depth of the
//! level cross no cut, no stay-down link and no lead of the level. Each move
//! of the level is a feed at one depth, so a proper crossing of two of them
//! is the verifier's crossing law.
//! Provenance: the proper crossing of two segments as in O'Rourke,
//! "Computational Geometry in C" (2nd ed., 1998), ch. 1, through
//! `camcraft_geometry::geo2d::segments_cross`. No vendor material consulted.

use super::exit::Exit;
use super::proof::Entry;
use super::room::path_of;
use crate::frame::PlanePoint;
use crate::link::Level;
use crate::verdict::{Refusal, Stage, Verdict};
use crate::{KERNEL_TOL, Point2};
use camcraft_geometry::geo2d::segments_cross;

/// Refusal reason: an entry feed at the depth of the level (a descent
/// stretch at depth or an entry lead) crosses a move of its level (#4629).
pub const DESCENT_CROSSES: &str = "an entry feed at the depth of its level must not cross a cut, a link or a lead of it";
/// Fallback reason: each lead-out arc that fits crosses a move of the level
/// (#4629), so the tool goes straight up.
pub const LEAD_OUT_CROSSES: &str = "each lead-out arc that fits crosses a cut, a link or a lead of its level";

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
    /// a shared end is no crossing: a lead-out starts on the end of its cut.
    fn crossed_by(&self, a: Point2, b: Point2) -> bool {
        let off = a.x.min(b.x) > self.hi.x || a.x.max(b.x) < self.lo.x || a.y.min(b.y) > self.hi.y || a.y.max(b.y) < self.lo.y;
        !off && self.pts.windows(2).any(|w| segments_cross(a, b, w[0], w[1]))
    }
}

/// The moves of `level` at its depth: the cuts made, the cuts planned and
/// the stay-down paths and leads of the level.
pub(super) fn moves(level: Level<'_>) -> Vec<Move> {
    let cuts = level.made().iter().chain(level.planned()).map(path_of);
    cuts.chain(level.links().iter().cloned()).filter(|p| p.len() >= 2).map(Move::of).collect()
}

/// True when a segment of `path` crosses one of `moves`.
pub(super) fn crosses(moves: &[Move], path: &[Point2]) -> bool {
    path.windows(2).any(|w| moves.iter().any(|m| m.crossed_by(w[0], w[1])))
}

/// The stretches of the descent of `e` that feed at the depth of the level
/// (the depth where the descent ends), in the plane. The crossing law holds
/// feeds at one depth (#4629): a helix or a ramp that is above the level
/// meets no move of it there, but a stretch at its depth is a feed of the
/// level as each cut is.
#[must_use]
pub fn descent_at_depth(e: &Entry) -> Vec<Vec<Point2>> {
    let Some(d) = e.descent().last().map(|q| q.depth()) else { return Vec::new() };
    let mut out: Vec<Vec<Point2>> = Vec::new();
    let mut run: Vec<Point2> = Vec::new();
    for q in e.approach().last().into_iter().chain(e.descent()) {
        if (q.depth() - d).abs() <= KERNEL_TOL {
            run.push(q.at());
        } else if run.len() >= 2 {
            out.push(std::mem::take(&mut run));
        } else {
            run.clear();
        }
    }
    if run.len() >= 2 {
        out.push(run);
    }
    out
}

/// Every feed of `e` at the depth of the level: each stretch of its descent
/// at that depth, plus any entry lead (which runs in the cut plane at that
/// depth, including the flat circle of a helix) (#4629).
#[must_use]
pub fn feeds_at_depth(e: &Entry) -> Vec<Vec<Point2>> {
    let mut out = descent_at_depth(e);
    if let Some(lead) = e.lead() {
        let pts: Vec<Point2> = lead.pts().iter().map(PlanePoint::at).collect();
        if pts.len() >= 2 {
            out.push(pts);
        }
    }
    out
}

/// Holds each feed of `e` at the depth of the level to the crossing law
/// against `avoid`, returning [`DESCENT_CROSSES`] at the start of the first
/// crossing stretch (#4629).
pub(super) fn check_entry(e: &Entry, avoid: &[Move]) -> Result<(), Refusal> {
    for path in feeds_at_depth(e) {
        if crosses(avoid, &path) {
            let at = path.first().copied().unwrap_or(Point2::new(0.0, 0.0));
            return Err(Refusal::new(Stage::Entry, DESCENT_CROSSES).at(at));
        }
    }
    Ok(())
}

/// `v` when each feed of its entry at the depth of the level crosses no move
/// of `level`, else the refusal [`DESCENT_CROSSES`] at the start of the
/// crossing stretch. A planner that does not read the level is held to the
/// law this way (#4629).
pub(super) fn checked(v: Verdict<Entry>, level: Level<'_>) -> Result<Verdict<Entry>, Refusal> {
    let Some(e) = v.out() else { return Ok(v) };
    check_entry(e, &moves(level))?;
    Ok(v)
}

/// `x` when its lead-out crosses no move of `level`, else the exit with no
/// lead-out that names [`LEAD_OUT_CROSSES`]: the tool goes straight up from
/// the end of the cut. A planner that does not read the level is held to
/// the law this way (#4629).
pub(super) fn checked_exit(x: Exit, level: Level<'_>) -> Result<Exit, Refusal> {
    let out: Option<Vec<Point2>> = x.lead_out().map(|l| l.iter().map(|q| q.at()).collect());
    match out {
        Some(path) if crosses(&moves(level), &path) => x.lifted(LEAD_OUT_CROSSES),
        _ => Ok(x),
    }
}
