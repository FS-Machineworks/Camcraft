//! Broken outlines that lost a whole piece (#9642). The pieces that are left can cover half of the
//! directions or less from a hole, so the angle test of `surround` does not find them. This module
//! says how far such an outline went before the piece was lost:
//!
//! - arcs of one circle, a quarter turn or more together: the circle;
//! - an outline that turns a half turn or less between its two outer free ends (a half arc, two
//!   sides of a rectangle): the pieces and their copy, turned by a half turn about the middle
//!   between these ends;
//! - an outline that turns more (a plate without one corner): the pieces, and the point where its
//!   two last sides meet.
//!
//! The reading is the convex hull of these points. A straight line alone has none. A closed chain
//! that is fully inside has no sure nesting. A part that a dimension stands on is not: it reaches
//! over the line of the hull.
//!
//! Provenance: our own reading of our own sketch chains (central symmetry, convex hull, intersection
//! of two lines: textbook material); no vendor material.

use super::curve::{Shape, cross, dist, dot, sub};
use super::marks::{Ring, along};
use super::outline::Outline;
use super::surround::Broken;
use super::{Budget, ChainError};
use crate::geo2d::{Loop, Point2};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The smallest turn of an arc that tells its circle. The margin is for the rounding of a drawing.
const QUARTER: f64 = FRAC_PI_2 - 0.02;
/// The largest sum of the two angles at the free ends of an outline that lost its other half. Two
/// right angles are half of a rectangle; the margin is for a half that is cut a little off.
const HALF: f64 = PI + PI / 6.0;

/// A broken outline as large as it was before it lost a piece.
pub(super) struct Whole<'a> {
    of: &'a Outline,
    /// Convex and counterclockwise.
    hull: Vec<Point2>,
    lo: Point2,
    hi: Point2,
}

/// The outlines of `outlines` that can have lost a piece, at their size before that.
pub(super) fn wholes<'a>(
    outlines: &'a [Outline],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<Whole<'a>>, ChainError> {
    let mut out = Vec::new();
    for of in outlines {
        work.spend(of.pieces.steps.len())?;
        if of.pieces.is_star(tol) {
            continue;
        }
        let Some(pts) = whole(of, tol, work)? else {
            continue;
        };
        let Some(hull) = hull(&pts) else {
            continue;
        };
        let far = f64::INFINITY;
        let (mut lo, mut hi) = (Point2::new(far, far), Point2::new(-far, -far));
        for p in &hull {
            lo = Point2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = Point2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        out.push(Whole { of, hull, lo, hi });
    }
    Ok(out)
}

/// The convex hull of `pts`; `None` when they stand on one line, or outside the range of the grid.
fn hull(pts: &[Point2]) -> Option<Vec<Point2>> {
    Some(Loop::convex_hull(pts).ok()??.points().to_vec())
}

/// The points of `outline` and of the piece that it lost.
fn whole(
    outline: &Outline,
    tol: f64,
    work: &mut Budget,
) -> Result<Option<Vec<Point2>>, ChainError> {
    if let Some(circle) = circle(outline, tol) {
        return Ok(Some(circle));
    }
    let steps = outline.pieces.steps.iter();
    let mut pts: Vec<Point2> = steps.flat_map(|&(_, a, b)| [a, b]).collect();
    let (Some(rim), Some((e, f))) = (hull(&pts), outer_ends(&outline.free, work)?) else {
        return Ok(None);
    };
    let (Some(at_e), Some(at_f)) = (corner(&rim, e, tol), corner(&rim, f, tol)) else {
        return Ok(None);
    };
    let middle = along(e, f, 0.5);
    if at_e.angle + at_f.angle <= HALF {
        let copy = |p: &Point2| Point2::new(2.0 * middle.x - p.x, 2.0 * middle.y - p.y);
        pts.extend(rim.iter().map(copy));
        return Ok(Some(pts));
    }
    // The two last sides go on until they meet, but not farther than the ends stand apart.
    let (u, v) = (at_e.on_from(f), at_f.on_from(e));
    let turn = cross(u, v);
    if turn.abs() > 1e-9 {
        let part = cross(sub(f, e), v) / turn;
        let meet = Point2::new(e.x + part * u.x, e.y + part * u.y);
        if part > 0.0 && dist(meet, middle) <= dist(e, f) {
            pts.push(meet);
            return Ok(Some(pts));
        }
    }
    Ok(None)
}

/// The circle of an outline whose pieces are arcs of it, when they turn far enough.
fn circle(outline: &Outline, tol: f64) -> Option<Vec<Point2>> {
    let mut first: Option<(Point2, f64)> = None;
    let mut turn = 0.0;
    for piece in &outline.pieces.all {
        let Shape::Arc {
            center,
            radius,
            sweep,
            ..
        } = piece.shape
        else {
            return None;
        };
        let &mut (c, r) = first.get_or_insert((center, radius));
        if dist(c, center) > tol || (r - radius).abs() > tol {
            return None;
        }
        turn += sweep.abs();
    }
    let (c, r) = first.filter(|_| turn >= QUARTER)?;
    let at = |k: u32| {
        let (sin, cos) = (TAU * f64::from(k) / 72.0).sin_cos();
        Point2::new(c.x + r * cos, c.y + r * sin)
    };
    Some((0..72).map(at).collect())
}

/// The two free ends that stand farthest from each other.
fn outer_ends(free: &[Point2], work: &mut Budget) -> Result<Option<(Point2, Point2)>, ChainError> {
    let ends = hull(free).unwrap_or_else(|| free.to_vec());
    work.spend(ends.len().saturating_mul(ends.len()))?;
    let pairs = ends
        .iter()
        .enumerate()
        .flat_map(|(i, &p)| ends.iter().skip(i + 1).map(move |&q| (p, q)));
    Ok(pairs.max_by(|p, q| dist(p.0, p.1).total_cmp(&dist(q.0, q.1))))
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
    Some(Corner {
        at,
        beside: [before, after],
        angle: cross(u, v).abs().atan2(dot(u, v)),
    })
}

impl Corner {
    /// The direction in which the last side goes on past its free end. `other` is the other free
    /// end: the side of the hull to it is the gap.
    fn on_from(&self, other: Point2) -> Point2 {
        let [p, q] = self.beside;
        let from = if dist(p, other) < dist(q, other) { q } else { p };
        sub(self.at, from)
    }
}

impl Whole<'_> {
    pub fn name(&self) -> &Broken {
        &self.of.name
    }

    /// Whether all of `ring` is inside.
    fn has_inside(&self, ring: &Ring, tol: f64) -> bool {
        let boxed = self.lo.x < ring.lo.x
            && self.lo.y < ring.lo.y
            && self.hi.x > ring.hi.x
            && self.hi.y > ring.hi.y;
        let next = self.hull.iter().cycle().skip(1);
        boxed
            && self.hull.iter().zip(next).all(|(&a, &b)| {
                let (u, length) = (sub(b, a), dist(a, b));
                let deep = |&p: &Point2| cross(u, sub(p, a)) > tol * length;
                ring.pts.iter().all(deep)
            })
    }

    /// Whether the outline can stand round the chain `at` of `rings`, whose innermost loop is
    /// `parent`.
    pub fn is_round(
        &self,
        at: usize,
        parent: Option<usize>,
        rings: &[Ring],
        tol: f64,
        work: &mut Budget,
    ) -> Result<bool, ChainError> {
        let Some(ring) = rings.get(at) else {
            return Ok(false);
        };
        if !self.has_inside(ring, tol) {
            return Ok(false);
        }
        work.spend(ring.pts.len() * self.hull.len())?;
        if let Some(loop_round) = parent.and_then(|i| rings.get(i)) {
            // A dimension outside of a part goes round no hole of it.
            work.spend(loop_round.pts.len() * self.hull.len())?;
            if !self.has_inside(loop_round, tol) && !self.is_drawn_in(loop_round, work)? {
                return Ok(false);
            }
        }
        // What is drawn in a chain goes round nothing outside of it.
        let Some(&first) = ring.pts.first() else {
            return Ok(false);
        };
        for (i, other) in rings.iter().enumerate() {
            work.spend(1)?;
            let apart = self.of.lo.x < other.lo.x
                || self.of.lo.y < other.lo.y
                || self.of.hi.x > other.hi.x
                || self.of.hi.y > other.hi.y;
            if i == at || apart {
                continue;
            }
            work.spend(other.pts.len())?;
            if !other.contains(first) && self.is_drawn_in(other, work)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether all ends of the straight steps of the outline are inside `ring`.
    fn is_drawn_in(&self, ring: &Ring, work: &mut Budget) -> Result<bool, ChainError> {
        let steps = &self.of.pieces.steps;
        work.spend(steps.len().saturating_mul(2 * ring.pts.len()))?;
        Ok(steps
            .iter()
            .all(|&(_, a, b)| ring.contains(a) && ring.contains(b)))
    }
}
