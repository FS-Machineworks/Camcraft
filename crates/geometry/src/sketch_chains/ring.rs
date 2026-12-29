//! A closed chain as a polygon, for the reading of the open pieces round it (#9580, #9675).
//!
//! Each reading gives the same answer when the drawing is mirrored or turned, when its order or its
//! directions change, and when a side is split: it uses lengths and areas, never a count of points.
//!
//! Provenance: our own reading of plane geometry (crossing number, segment intersection, centroid of
//! a polygon, clip of a segment by half planes: textbook material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::{ClosedChain, SketchChainRef};
use crate::drawing::Entity2D;
use crate::geo2d::Point2;

/// The chord error (mm) of the polygon.
const CHORD: f64 = 0.02;
/// The smallest sine of the turn at an inner corner.
const INNER: f64 = 0.01;

/// A closed chain as a polygon, with its box.
pub(super) struct Ring {
    pub pts: Vec<Point2>,
    pub lo: Point2,
    pub hi: Point2,
    /// The centroid of the area.
    pub middle: Point2,
    /// The sides that are drawn as lines. A side of the polygon can be a step along an arc.
    lines: Vec<(Point2, Point2)>,
}

impl Ring {
    pub fn of(chain: &ClosedChain) -> Ring {
        let pts = SketchChainRef::Closed(chain).sample(CHORD);
        let (lo, hi) = bounds(&pts);
        let middle = centroid(&pts).unwrap_or(along(lo, hi, 0.5));
        let lines = chain.segments.iter().filter_map(|segment| {
            let is_line = matches!(segment.curve, Entity2D::Line { .. });
            is_line.then_some((segment.start, segment.end))
        });
        Ring {
            pts,
            lo,
            hi,
            middle,
            lines: lines.collect(),
        }
    }

    pub fn size(&self) -> f64 {
        dist(self.lo, self.hi)
    }

    pub fn sides(&self) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        let next = self.pts.iter().cycle().skip(1);
        self.pts.iter().zip(next).map(|(&a, &b)| (a, b))
    }

    pub fn contains(&self, p: Point2) -> bool {
        self.sides().fold(false, |inside, (a, b)| {
            let over =
                (a.y > p.y) != (b.y > p.y) && a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) > p.x;
            inside ^ over
        })
    }

    /// Whether `p` stands within `reach` of the rim.
    pub fn is_near(&self, p: Point2, reach: f64) -> bool {
        self.sides().any(|(a, b)| off(p, a, b) <= reach)
    }

    /// Whether the rim has an inner corner within `reach` of `p`: there the ring is not convex.
    pub fn has_inner_corner(&self, p: Point2, reach: f64) -> bool {
        let area: f64 = self
            .sides()
            .map(|(a, b)| cross(sub(a, self.lo), sub(b, self.lo)))
            .sum();
        let next = self.sides().skip(1).chain(self.sides().take(1));
        self.sides().zip(next).any(|((a, b), (_, c))| {
            let (u, v) = (sub(b, a), sub(c, b));
            let turn = cross(u, v) * area.signum();
            turn < -INNER * dist(a, b) * dist(b, c) && dist(b, p) <= reach
        })
    }

    /// Whether the box of the ring, wider by `reach`, meets the box from `lo` to `hi`.
    pub fn meets(&self, (lo, hi): (Point2, Point2), reach: f64) -> bool {
        lo.x <= self.hi.x + reach
            && hi.x >= self.lo.x - reach
            && lo.y <= self.hi.y + reach
            && hi.y >= self.lo.y - reach
    }

    /// Where the line from `a` to `b` crosses the ring, as parts of its length.
    pub fn cuts(&self, a: Point2, b: Point2) -> Vec<f64> {
        let u = sub(b, a);
        let at = |(c, d): (Point2, Point2)| {
            let (v, w) = (sub(d, c), sub(c, a));
            let turn = cross(u, v);
            // Parallel lines do not cross.
            if turn == 0.0 {
                return None;
            }
            let (s, t) = (cross(w, v) / turn, cross(w, u) / turn);
            ((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)).then_some(s)
        };
        self.sides().filter_map(at).collect()
    }

    /// The part of the axis through `at` along the unit vector `u` that the ring covers.
    pub fn extent(&self, at: Point2, u: Point2) -> (f64, f64) {
        let first = (f64::INFINITY, f64::NEG_INFINITY);
        self.pts.iter().fold(first, |(lo, hi), &p| {
            let t = dot(sub(p, at), u);
            (lo.min(t), hi.max(t))
        })
    }

    /// Whether more than half of the rim lies deeper than `tol` in the convex polygon `hull`.
    pub fn is_mostly_in(&self, hull: &[Point2], tol: f64) -> bool {
        let (mut all, mut inside) = (0.0, 0.0);
        for (a, b) in self.sides() {
            let length = dist(a, b);
            all += length;
            inside += length * part_in(hull, a, b, tol);
        }
        inside > 0.5 * all + tol
    }

    /// Whether all of the ring lies deeper than `tol` in the convex polygon `hull`.
    pub fn is_all_in(&self, hull: &[Point2], tol: f64) -> bool {
        self.pts
            .iter()
            .all(|&p| edges(hull).all(|(a, b)| cross(sub(b, a), sub(p, a)) > tol * dist(a, b)))
    }

    /// Whether the piece runs along the rim, as a side that is drawn a second time does, or the cut
    /// line of a sheet along the side of a part.
    pub fn has_along(&self, piece: &Piece, steps: &[(Point2, Point2)], tol: f64) -> bool {
        if piece.shape != Shape::Line {
            // The rim is a polygon here, so an arc on it stands off by its chord error.
            let near = |&(a, b): &(Point2, Point2)| {
                self.is_near(a, CHORD + tol) && self.is_near(b, CHORD + tol)
            };
            return steps.iter().all(near);
        }
        let (a, length) = (piece.a, dist(piece.a, piece.b));
        if length <= tol {
            return false;
        }
        let u = scaled(sub(piece.b, a), 1.0 / length);
        self.lines.iter().any(|&(c, d)| {
            let (v, w) = (sub(c, a), sub(d, a));
            let (s, t) = (dot(v, u), dot(w, u));
            let over = s.max(t).min(length) - s.min(t).max(0.0);
            cross(u, v).abs() <= tol && cross(u, w).abs() <= tol && over > tol
        })
    }
}

/// The box of `pts`.
pub(super) fn bounds(pts: &[Point2]) -> (Point2, Point2) {
    let far = f64::INFINITY;
    let first = (Point2::new(far, far), Point2::new(-far, -far));
    pts.iter().fold(first, |(lo, hi), p| {
        (
            Point2::new(lo.x.min(p.x), lo.y.min(p.y)),
            Point2::new(hi.x.max(p.x), hi.y.max(p.y)),
        )
    })
}

/// The centroid of the area of a polygon; `None` when it has no area.
fn centroid(pts: &[Point2]) -> Option<Point2> {
    // From the first point, so that a place far from the origin loses no digits.
    let &first = pts.first()?;
    let (mut area, mut x, mut y) = (0.0, 0.0, 0.0);
    for w in pts.windows(2) {
        let &[a, b] = w else { continue };
        let (u, v) = (sub(a, first), sub(b, first));
        let part = cross(u, v);
        area += part;
        x += part * (u.x + v.x);
        y += part * (u.y + v.y);
    }
    let at = Point2::new(first.x + x / (3.0 * area), first.y + y / (3.0 * area));
    (at.x.is_finite() && at.y.is_finite()).then_some(at)
}

fn edges(hull: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    let next = hull.iter().cycle().skip(1);
    hull.iter().zip(next).map(|(&a, &b)| (a, b))
}

/// The part of the line from `a` to `b` that lies deeper than `tol` in the convex polygon `hull`,
/// which is counterclockwise.
fn part_in(hull: &[Point2], a: Point2, b: Point2, tol: f64) -> f64 {
    let (mut from, mut to) = (0.0f64, 1.0f64);
    for (c, d) in edges(hull) {
        let (u, deep) = (sub(d, c), tol * dist(c, d));
        let (p, q) = (cross(u, sub(a, c)) - deep, cross(u, sub(b, c)) - deep);
        if p <= 0.0 && q <= 0.0 {
            return 0.0;
        }
        if p < 0.0 {
            from = from.max(p / (p - q));
        } else if q < 0.0 {
            to = to.min(p / (p - q));
        }
    }
    (to - from).max(0.0)
}

pub(super) fn along(a: Point2, b: Point2, part: f64) -> Point2 {
    Point2::new(a.x + part * (b.x - a.x), a.y + part * (b.y - a.y))
}

pub(super) fn scaled(u: Point2, by: f64) -> Point2 {
    Point2::new(by * u.x, by * u.y)
}

/// The distance from `p` to the segment from `a` to `b`.
pub(super) fn off(p: Point2, a: Point2, b: Point2) -> f64 {
    let (u, v) = (sub(b, a), sub(p, a));
    let square = dot(u, u);
    let part = if square > 0.0 {
        (dot(u, v) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, along(a, b, part))
}
