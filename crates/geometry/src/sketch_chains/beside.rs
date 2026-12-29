//! How one side of a broken outline stands to a closed chain: it goes through the rim, it has the chain
//! straight beside it, or it opens to it (#9675, #9642).
//!
//! Provenance: our own reading of our own sketch chains (projection on a line, tangents of a circle:
//! textbook material); no vendor material.

use super::curve::{Piece, Shape, dist, sub};
use super::ring::{Ring, along, scaled};
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::f64::consts::PI;

/// The largest turn of an arc that is read as a half turn. The margin is for the rounding of a
/// drawing.
const HALF_TURN: f64 = PI + 0.02;

/// In how many places a side goes over the rim of a chain.
#[derive(PartialEq)]
pub(super) enum Cuts {
    None,
    /// Its end is in the chain, away from the rim.
    One,
    Two,
}

pub(super) fn cuts(
    piece: &Piece,
    steps: &[(Point2, Point2)],
    ring: &Ring,
    tol: f64,
    work: &mut Budget,
) -> Result<Cuts, ChainError> {
    if !ring.meets(piece.bounds(), tol) {
        return Ok(Cuts::None);
    }
    work.spend((2 + steps.len()).saturating_mul(ring.pts.len()))?;
    let at = |&(a, b): &(Point2, Point2)| {
        let parts = ring.cuts(a, b).into_iter();
        parts.map(move |part| along(a, b, part))
    };
    let places: Vec<Point2> = steps.iter().flat_map(at).collect();
    let Some(&first) = places.first() else {
        return Ok(Cuts::None);
    };
    // A cut at a corner of the polygon counts two times, so the places decide and not their number.
    if places.iter().any(|&place| dist(place, first) > 2.0 * tol) {
        return Ok(Cuts::Two);
    }
    let is_in = |end: Point2| ring.contains(end) && !ring.is_near(end, tol);
    let ends_in = is_in(piece.a) || is_in(piece.b);
    Ok(if ends_in { Cuts::One } else { Cuts::None })
}

/// Whether a part of `ring` stands straight out from the side `piece`, at any distance. An arc of less
/// than a half turn is read as its chord. A larger one shows its circle.
pub(super) fn stands_beside(piece: &Piece, ring: &Ring, tol: f64) -> bool {
    let length = dist(piece.a, piece.b);
    let is_flat = match piece.shape {
        Shape::Line => true,
        Shape::Arc { sweep, .. } => sweep.abs() < 2.0 * PI - HALF_TURN,
        Shape::Circle { .. } => false,
    };
    if !is_flat || length <= tol {
        return false;
    }
    let (from, to) = ring.extent(piece.a, scaled(sub(piece.b, piece.a), 1.0 / length));
    to.min(length) - from.max(0.0) > tol
}

/// Whether all of `ring` stands between the two lines on which the arc `piece` goes on.
pub(super) fn opens_to(piece: &Piece, ring: &Ring, tol: f64) -> bool {
    let Shape::Arc {
        center,
        radius,
        sweep,
        ..
    } = piece.shape
    else {
        return false;
    };
    // A point is on the inner side of the tangent at `end` when it is nearer to the centre than the
    // tangent is, seen along the radius.
    let deep = |end: Point2| {
        let (_, far) = ring.extent(center, scaled(sub(end, center), 1.0 / radius));
        far < radius - tol
    };
    sweep.abs() <= HALF_TURN && deep(piece.a) && deep(piece.b)
}
