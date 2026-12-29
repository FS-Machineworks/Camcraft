//! A run of linked open pieces at its size before it lost a piece (#9642):
//!
//! - arcs of one circle: the circle;
//! - a run that turns a half turn or less between its two outer free ends (two sides of a
//!   rectangle, half of a plate): the pieces and their copy, turned by a half turn about the middle
//!   between these ends;
//! - a run that turns more (a plate without one corner): the pieces, and the point where its two last
//!   sides meet.
//!
//! The reading is the convex hull of these points. It also says if the run is bounded: a run that
//! turns more than a half turn, or that has no wide opening, does not go on far past its hull.
//!
//! Provenance: our own reading of our own sketch chains (central symmetry, convex hull, intersection
//! of two lines: textbook material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::ring::along;
use super::{Budget, ChainError};
use crate::geo2d::{Loop, Point2};
use std::f64::consts::{PI, TAU};

/// The largest sum of the two angles at the free ends of a run that lost its other half. Two right
/// angles are half of a rectangle; the margin is for a half that is cut a little off.
const HALF: f64 = PI + PI / 6.0;
/// A run whose outer free ends stand farther apart than this part of its size is open wide.
const WIDE: f64 = 0.5;
/// A corner of a hull whose angle is nearer than this to a half turn is a rounding: its end stands on
/// a side.
const FLAT: f64 = 1e-3;
/// Two distances that differ by less than this (mm) are equal.
const EQUAL: f64 = 1e-3;

/// What a run of open pieces can have been.
pub(super) struct Whole {
    /// Convex and counterclockwise; `None` for a straight line.
    pub hull: Option<Vec<Point2>>,
    /// Whether the outline can go on far past the hull.
    pub is_open_wide: bool,
}

/// The convex hull of `pts`; `None` when they stand on one line. An outline that is too far out for
/// the grid is not read.
pub(super) fn hull(pts: &[Point2]) -> Result<Option<Vec<Point2>>, ChainError> {
    let hull = Loop::convex_hull(pts).map_err(|_| ChainError::TooComplex)?;
    Ok(hull.map(|hull| hull.points().to_vec()))
}

/// Reads the run of `pieces`, whose straight steps have the ends `pts`. `free` are its ends that
/// stand near no other end.
pub(super) fn whole(
    pieces: &[Piece],
    mut pts: Vec<Point2>,
    free: &[Point2],
    tol: f64,
    work: &mut Budget,
) -> Result<Whole, ChainError> {
    if let Some(circle) = circle(pieces, tol) {
        return Ok(Whole {
            hull: hull(&circle)?,
            is_open_wide: true,
        });
    }
    let rim = hull(&pts)?;
    let pairs = outer_ends(free, work)?;
    let Some(rim) = rim else {
        return Ok(Whole {
            hull: None,
            is_open_wide: !pairs.is_empty(),
        });
    };
    let mut is_open_wide = false;
    for (e, f) in pairs {
        work.spend(rim.len())?;
        let (Some(at_e), Some(at_f)) = (corner(&rim, e, tol), corner(&rim, f, tol)) else {
            let far = |p: &Point2| dist(*p, e).max(dist(*p, f));
            let size = rim.iter().map(far).fold(0.0, f64::max);
            is_open_wide |= dist(e, f) > WIDE * size;
            continue;
        };
        if at_e.angle + at_f.angle <= HALF {
            pts.extend(half_turn(&rim, along(e, f, 0.5)));
            is_open_wide = true;
            continue;
        }
        pts.extend(meet(&at_e, &at_f));
    }
    Ok(Whole {
        hull: hull(&pts)?,
        is_open_wide,
    })
}

/// All sides of a region as one outline, whose straight steps are `steps`: the hull, and what each
/// opening of it can hold. An opening is a side of the hull between two free ends.
pub(super) fn with_openings(
    steps: &[(Point2, Point2)],
    free: &[Point2],
    tol: f64,
    work: &mut Budget,
) -> Result<Option<Vec<Point2>>, ChainError> {
    let mut pts: Vec<Point2> = steps.iter().flat_map(|&(a, b)| [a, b]).collect();
    let Some(mut rim) = hull(&pts)? else {
        return Ok(None);
    };
    // A point on a side of the hull is a corner of it at some angles of the drawing only. It would stand
    // between two free ends that are neighbours.
    let all = rim.clone();
    rim.retain(|&p| corner(&all, p, 0.0).is_some());
    work.spend(rim.len().saturating_mul(free.len()))?;
    let is_free = |p: Point2| free.iter().any(|&end| dist(end, p) <= tol);
    for (&e, &f) in rim.iter().zip(rim.iter().cycle().skip(1)) {
        if !is_free(e) || !is_free(f) {
            continue;
        }
        let (Some(at_e), Some(at_f)) = (corner(&rim, e, tol), corner(&rim, f, tol)) else {
            continue;
        };
        if at_e.angle + at_f.angle <= HALF {
            pts.extend(half_turn(&rim, along(e, f, 0.5)));
        } else {
            pts.extend(meet(&at_e, &at_f));
        }
    }
    hull(&pts)
}

/// The points of `rim`, turned by a half turn about `middle`.
fn half_turn(rim: &[Point2], middle: Point2) -> impl Iterator<Item = Point2> + '_ {
    let copy = move |p: &Point2| Point2::new(2.0 * middle.x - p.x, 2.0 * middle.y - p.y);
    rim.iter().map(copy)
}

/// Where the two last sides meet when they go on past their free ends. The angle between them is 30
/// degrees or more, so the point is not farther than two times the opening.
fn meet(at_e: &Corner, at_f: &Corner) -> Option<Point2> {
    let (e, f) = (at_e.at, at_f.at);
    let (u, v) = (at_e.on_from(f), at_f.on_from(e));
    let turn = cross(u, v);
    let (part, other) = (cross(sub(f, e), v) / turn, cross(sub(f, e), u) / turn);
    let ahead = part > 0.0 && other > 0.0 && part.is_finite();
    ahead.then(|| Point2::new(e.x + part * u.x, e.y + part * u.y))
}

/// The circle of pieces that are all arcs of it.
fn circle(pieces: &[Piece], tol: f64) -> Option<Vec<Point2>> {
    let mut first: Option<(Point2, f64)> = None;
    for piece in pieces {
        let (Shape::Arc { center, radius, .. } | Shape::Circle { center, radius }) = piece.shape
        else {
            return None;
        };
        let &mut (c, r) = first.get_or_insert((center, radius));
        if dist(c, center) > tol || (r - radius).abs() > tol {
            return None;
        }
    }
    let (c, r) = first?;
    let at = |k: u32| {
        let (sin, cos) = (TAU * f64::from(k) / 72.0).sin_cos();
        Point2::new(c.x + r * cos, c.y + r * sin)
    };
    Some((0..72).map(at).collect())
}

/// The two free ends that stand farthest from each other. All pairs that are equally far count, so
/// that the order of the ends decides nothing.
fn outer_ends(free: &[Point2], work: &mut Budget) -> Result<Vec<(Point2, Point2)>, ChainError> {
    let ends = hull(free)?.unwrap_or_else(|| free.to_vec());
    work.spend(ends.len().saturating_mul(ends.len()))?;
    let mut pairs = Vec::new();
    for (i, &p) in ends.iter().enumerate() {
        pairs.extend(ends.iter().skip(i + 1).map(|&q| (p, q)));
    }
    let far = pairs.iter().map(|&(p, q)| dist(p, q)).fold(0.0, f64::max);
    pairs.retain(|&(p, q)| dist(p, q) >= far - EQUAL);
    Ok(pairs)
}

/// A corner of a hull, with its two neighbours.
struct Corner {
    at: Point2,
    beside: [Point2; 2],
    angle: f64,
}

/// The corner of `rim` at `end`; `None` when the end stands inside, or on a side.
fn corner(rim: &[Point2], end: Point2, tol: f64) -> Option<Corner> {
    let i = rim.iter().position(|&p| dist(p, end) <= tol)?;
    let at = *rim.get(i)?;
    let before = *rim.get((i + rim.len() - 1) % rim.len())?;
    let after = *rim.get((i + 1) % rim.len())?;
    let (u, v) = (sub(before, at), sub(after, at));
    let angle = cross(u, v).abs().atan2(dot(u, v));
    (angle < PI - FLAT).then_some(Corner {
        at,
        beside: [before, after],
        angle,
    })
}

impl Corner {
    /// The direction in which the last side goes on past its free end. `other` is the other free
    /// end: the side of the hull to it is the gap.
    fn on_from(&self, other: Point2) -> Point2 {
        let [p, q] = self.beside;
        let from = if dist(p, other) < dist(q, other) {
            q
        } else {
            p
        };
        sub(self.at, from)
    }
}
