//! The open pieces of a drawing as strokes (#9675): lines that go straight on over a common end are
//! one line, and arcs of one circle that meet are one arc. So a side that is drawn in two halves
//! reads as the side that is drawn in one piece.
//!
//! Provenance: our own reading of our own sketch chains (disjoint sets over joined ends, sweep over
//! sorted boxes: textbook material); no vendor material.

use super::connect::{Sets, clusters};
use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::outline::Outline;
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::f64::consts::{PI, TAU};

/// The largest sine between two lines that go straight on.
const STRAIGHT: f64 = 1e-3;
/// The largest turn of one straight step along an arc.
const STEP: f64 = PI / 18.0;

/// One stroke, with the number of the broken outline that it comes from.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub piece: Piece,
    pub of: usize,
}

/// The strokes of all `outlines`.
pub(super) fn strokes(
    outlines: &[Outline],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<Stroke>, ChainError> {
    let mut all: Vec<(usize, Piece)> = Vec::new();
    for (of, outline) in outlines.iter().enumerate() {
        all.extend(outline.pieces.iter().map(|&piece| (of, piece)));
    }
    let joints = clusters(&all, tol, work)?;
    let mut sets = Sets::new(all.len());
    for ends in &joints.members {
        work.spend(ends.len().saturating_mul(ends.len()))?;
        // An end goes on in one other piece at most.
        let mut taken = vec![false; ends.len()];
        for (k, &end) in ends.iter().enumerate() {
            for (l, &other) in ends.iter().enumerate().skip(k + 1) {
                if taken.get(k) != Some(&false) || taken.get(l) != Some(&false) {
                    continue;
                }
                let (i, j) = (sets.find(end / 2), sets.find(other / 2));
                let (Some(&(of, p)), Some(&(with, q))) = (all.get(i), all.get(j)) else {
                    continue;
                };
                if i == j {
                    continue;
                }
                let Some(joined) = join(&p, &q, tol) else {
                    continue;
                };
                sets.union(i, j);
                if let Some(slot) = all.get_mut(i.min(j)) {
                    *slot = (of.min(with), joined);
                }
                for at in [k, l] {
                    if let Some(slot) = taken.get_mut(at) {
                        *slot = true;
                    }
                }
            }
        }
    }
    let roots = (0..all.len()).filter(|&i| sets.find(i) == i);
    let stroke = |i: usize| all.get(i).map(|&(of, piece)| Stroke { piece, of });
    Ok(roots
        .collect::<Vec<_>>()
        .into_iter()
        .filter_map(stroke)
        .collect())
}

/// The one line or the one arc of two pieces that meet at an end.
fn join(p: &Piece, q: &Piece, tol: f64) -> Option<Piece> {
    match (p.shape, q.shape) {
        (Shape::Line, Shape::Line) => {
            let ways = [
                (p.a, p.b, q.a, q.b),
                (p.a, p.b, q.b, q.a),
                (p.b, p.a, q.a, q.b),
                (p.b, p.a, q.b, q.a),
            ];
            let on = |&(a, m, n, b): &(Point2, Point2, Point2, Point2)| {
                let (u, v) = (sub(m, a), sub(b, n));
                let long = dot(u, u).sqrt() * dot(v, v).sqrt();
                dist(m, n) <= tol && dot(u, v) > 0.0 && cross(u, v).abs() <= STRAIGHT * long
            };
            ways.into_iter()
                .find(on)
                .map(|(a, _, _, b)| Piece::line(a, b))
        }
        (
            Shape::Arc {
                center,
                radius,
                start,
                sweep,
            },
            Shape::Arc {
                center: other,
                radius: size,
                start: from,
                sweep: turn,
            },
        ) => {
            if dist(center, other) > tol || (radius - size).abs() > tol {
                return None;
            }
            // The two arcs counterclockwise: the first one ends where the second one starts.
            let first = (start.min(start + sweep), sweep.abs());
            let second = (from.min(from + turn), turn.abs());
            let slack = 2.0 * tol / radius;
            let meets = |p: (f64, f64), q: (f64, f64)| {
                let gap = (q.0 - p.0 - p.1).rem_euclid(TAU);
                gap <= slack || gap >= TAU - slack
            };
            let at = if meets(first, second) {
                first.0
            } else if meets(second, first) {
                second.0
            } else {
                return None;
            };
            let sum = (first.1 + second.1).min(TAU);
            let on = |angle: f64| {
                Point2::new(
                    center.x + radius * angle.cos(),
                    center.y + radius * angle.sin(),
                )
            };
            Some(Piece {
                shape: Shape::Arc {
                    center,
                    radius,
                    start: at,
                    sweep: sum,
                },
                a: on(at),
                b: on(at + sum),
                reversed: false,
            })
        }
        _ => None,
    }
}

/// The piece as straight steps.
pub(super) fn steps(piece: &Piece) -> Vec<(Point2, Point2)> {
    let (center, radius, start, sweep) = match piece.shape {
        Shape::Line => return vec![(piece.a, piece.b)],
        Shape::Arc {
            center,
            radius,
            start,
            sweep,
        } => (center, radius, start, sweep),
        Shape::Circle { center, radius } => (center, radius, 0.0, TAU),
    };
    // A sweep is at most a turn, so this is at most 37 steps.
    let n = (sweep.abs() / STEP).ceil().clamp(1.0, 37.0) as usize;
    let on = |k: usize| {
        let angle = start + sweep * (k as f64 / n as f64);
        Point2::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        )
    };
    (0..n).map(|k| (on(k), on(k + 1))).collect()
}
