//! The proof that a run of open pieces is a dimension of one closed chain (#9675). `reach` reads it for
//! a run that is no outline with a gap (`gate`).
//!
//! Provenance: our own reading of our own sketch chains (projection on a line: textbook material); no
//! vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::gate::Loose;
use super::outline::LINK;
use super::ring::{Ring, scaled};
use super::{Budget, ChainError};
use crate::geo2d::Point2;

/// The largest sine between two parallel lines.
const PARALLEL: f64 = 1e-3;

/// Whether the run of `pieces`, which has the points `pts`, is a dimension that stands on `ring`: two parallel
/// lines of it are in line with the two outer sides of the ring, and all of it stays between these
/// two and past one end of the ring. An outline that goes round the ring goes outside of them.
pub(super) fn is_dimension_of(
    pieces: &[&Piece],
    pts: &Loose<[Point2]>,
    ring: &Ring,
    tol: f64,
    work: &mut Budget,
) -> Result<bool, ChainError> {
    let is_line = |piece: &&Piece| piece.shape == Shape::Line;
    let lines: Vec<&Piece> = pieces.iter().copied().filter(is_line).collect();
    for (k, p) in lines.iter().enumerate() {
        work.spend(ring.pts.len() + lines.len())?;
        let length = dist(p.a, p.b);
        if length <= tol {
            continue;
        }
        let u = scaled(sub(p.b, p.a), 1.0 / length);
        // The line stands on one outer side when all of the ring is on one side of it.
        let across = Point2::new(-u.y, u.x);
        let (lo, hi) = ring.extent(p.a, across);
        let far = if lo.abs() <= tol {
            hi
        } else if hi.abs() <= tol {
            lo
        } else {
            continue;
        };
        let on_far = |q: &&&Piece| {
            let v = sub(q.b, q.a);
            let off = |r: Point2| (dot(sub(r, p.a), across) - far).abs() <= tol;
            off(q.a) && off(q.b) && cross(u, v).abs() <= PARALLEL * dist(q.a, q.b)
        };
        // The two lines stand past the same end of the ring, and not beside it.
        let (from, to) = ring.extent(p.a, u);
        let past = |q: &Piece| {
            let (s, t) = (dot(sub(q.a, p.a), u), dot(sub(q.b, p.a), u));
            if s.min(t) >= to - LINK {
                1
            } else if s.max(t) <= from + LINK {
                -1
            } else {
                0
            }
        };
        let end = past(p);
        let is_between = |r: &Point2| {
            let (s, t) = (dot(sub(*r, p.a), u), dot(sub(*r, p.a), across));
            let is_past = (end > 0 && s >= to - LINK) || (end < 0 && s <= from + LINK);
            is_past && t >= far.min(0.0) - tol && t <= far.max(0.0) + tol
        };
        work.spend(pts.len())?;
        if end != 0
            && pts.iter().all(is_between)
            && lines
                .iter()
                .skip(k + 1)
                .filter(on_far)
                .any(|q| past(q) == end)
        {
            return Ok(true);
        }
    }
    Ok(false)
}
