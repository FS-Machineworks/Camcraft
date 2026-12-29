//! Whether open pieces go round a closed chain together (#9675): the geometry behind `gate`.
//!
//! Provenance: our own reading of our own sketch chains (half planes, sorted directions: textbook
//! material); no vendor material.

use super::corner::NEAR;
use super::curve::{Piece, cross, dist, sub};
use super::ring::{Ring, along, scaled};
use super::stroke::steps;
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::f64::consts::{PI, TAU};

/// The margin (radian) on the half turn that lines round a chain can leave open. Three sides of a
/// rectangle leave exactly a half turn open.
pub(super) const OPEN: f64 = 0.02;

/// A line or an arc, with the strokes that it is made of.
pub(super) struct Side {
    steps: Vec<(Point2, Point2)>,
    ends: [Point2; 2],
    /// The numbers of the strokes that it is made of.
    pub of: Vec<usize>,
    pub is_cross: bool,
}

impl Side {
    pub fn of(piece: &Piece, of: Vec<usize>, is_cross: bool) -> Side {
        Side {
            steps: steps(piece),
            ends: [piece.a, piece.b],
            of,
            is_cross,
        }
    }

    /// Whether the nearest ends of the two stand nearer to each other than each side is long.
    fn is_near(&self, other: &Side) -> bool {
        let long = |side: &Side| side.steps.iter().map(|&(a, b)| dist(a, b)).sum::<f64>();
        let apart = self
            .ends
            .iter()
            .flat_map(|&p| other.ends.map(|q| dist(p, q)));
        apart.fold(f64::INFINITY, f64::min) <= long(self).min(long(other))
    }
}

/// A step of a side that has all of a chain on one side of it, with the direction away from the chain.
pub(super) struct Facing<'a> {
    pub side: &'a Side,
    step: (Point2, Point2),
    angle: f64,
}

impl Facing<'_> {
    /// Whether the two cross away from the ends of both. Two sides that go on a little past their
    /// corner cross there too, and stay sides.
    fn crosses(&self, other: &Facing) -> bool {
        let ((a, b), (c, d)) = (self.step, other.step);
        let (u, v, w) = (sub(b, a), sub(d, c), sub(c, a));
        let turn = cross(u, v);
        let (s, t) = (cross(w, v) / turn, cross(w, u) / turn);
        if !((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)) {
            return false;
        }
        let at = along(a, b, s);
        let is_inner = |side: &Side| {
            let [p, q] = side.ends;
            let near = NEAR.min(0.1 * dist(p, q));
            dist(at, p) > near && dist(at, q) > near
        };
        is_inner(self.side) && is_inner(other.side)
    }
}

/// The steps of `sides` that have all of `ring` on one side, sorted by their direction.
pub(super) fn facing<'a>(
    sides: &[&'a Side],
    ring: &Ring,
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<Facing<'a>>, ChainError> {
    let (middle, half) = (along(ring.lo, ring.hi, 0.5), 0.5 * ring.size());
    let mut out = Vec::new();
    for &side in sides {
        for &(a, b) in &side.steps {
            work.spend(1)?;
            let length = dist(a, b);
            if length <= tol {
                continue;
            }
            let u = scaled(sub(b, a), 1.0 / length);
            // The distance of the chain from the line, to its left. The box is enough far away.
            let left = cross(u, sub(middle, a));
            let (lo, hi) = if left.abs() > half {
                (left, left)
            } else {
                work.spend(ring.pts.len())?;
                ring.extent(a, Point2::new(-u.y, u.x))
            };
            let away = if lo >= -tol {
                Point2::new(u.y, -u.x)
            } else if hi <= tol {
                Point2::new(-u.y, u.x)
            } else {
                continue;
            };
            let angle = away.y.atan2(away.x);
            out.push(Facing {
                side,
                step: (a, b),
                angle,
            });
        }
    }
    out.sort_by(|p, q| p.angle.total_cmp(&q.angle));
    Ok(out)
}

/// Whether three of `all` go round the chain: no two of them cross, they are not all parallel, and no
/// gap between their directions is wider than a half turn. With `is_near`, neighbours of the three also
/// end nearer to each other than they are long.
pub(super) fn go_round(
    all: &[Facing],
    is_near: bool,
    work: &mut Budget,
) -> Result<bool, ChainError> {
    let is_pair = |p: &Facing, q: &Facing| !p.crosses(q) && (!is_near || p.side.is_near(q.side));
    let is_small = |gap: f64| gap <= PI + OPEN;
    let (Some(first), Some(last)) = (all.first(), all.last()) else {
        return Ok(false);
    };
    let angles = || all.iter().map(|facing| facing.angle);
    let widest = angles().zip(angles().skip(1)).map(|(p, q)| q - p);
    let widest = widest.fold(first.angle + TAU - last.angle, f64::max);
    let is_turned = |p: f64, q: f64| (p - q).sin().abs() > OPEN;
    if !is_small(widest) || !angles().any(|angle| is_turned(angle, first.angle)) {
        return Ok(false);
    }
    for (i, p) in all.iter().enumerate() {
        for (j, q) in all.iter().enumerate().skip(i + 1) {
            work.spend(1)?;
            if !is_small(q.angle - p.angle) {
                break;
            }
            if !is_pair(p, q) {
                continue;
            }
            // The third one is not nearer than a half turn to the first one, seen past the last one.
            let from = all
                .partition_point(|r| r.angle < p.angle + PI - OPEN)
                .max(j + 1);
            for r in all.iter().skip(from) {
                work.spend(1)?;
                if !is_small(r.angle - q.angle) {
                    break;
                }
                let is_flat = !is_turned(p.angle, q.angle) && !is_turned(q.angle, r.angle);
                if !is_flat && !p.crosses(r) && is_pair(q, r) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}
