//! The open straight strokes of a drawing as lines (#9675), for the proofs of `marks`. A line that is
//! drawn as dashes is read as one line too. The gap between two dashes is at most as long as the
//! shorter one.
//!
//! Provenance: our own reading of plane geometry (projection on a line, sweep over sorted boxes:
//! textbook material); no vendor material.

use super::connect::Sets;
use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::ring::along;
use super::stroke::Stroke;
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::collections::BTreeMap;

/// The margin on a limit that a good drawing reaches exactly.
pub(super) const ROUND: f64 = 1.01;

/// A straight line, with its box and the strokes that it is made of.
pub(super) struct Line {
    pub a: Point2,
    pub b: Point2,
    pub lo: Point2,
    pub hi: Point2,
    pub of: Vec<usize>,
    /// Whether it is no dash of a longer line.
    pub is_whole: bool,
}

impl Line {
    fn of(a: Point2, b: Point2, of: Vec<usize>) -> Line {
        let (lo, hi) = Piece::line(a, b).bounds();
        Line {
            a,
            b,
            lo,
            hi,
            of,
            is_whole: true,
        }
    }

    pub fn length(&self) -> f64 {
        dist(self.a, self.b)
    }

    pub fn middle(&self) -> Point2 {
        along(self.a, self.b, 0.5)
    }

    /// Whether `p` stands on the straight line through the two ends.
    pub fn is_on(&self, p: Point2, tol: f64) -> bool {
        let u = sub(self.b, self.a);
        cross(u, sub(p, self.a)).abs() <= tol * self.length()
    }

    /// Whether `other` is the next dash of the same line.
    fn goes_on_in(&self, other: &Line, tol: f64) -> bool {
        let (long, short) = if self.length() < other.length() {
            (other, self)
        } else {
            (self, other)
        };
        let (u, length) = (sub(long.b, long.a), long.length());
        let at = |p: Point2| dot(sub(p, long.a), u) / length;
        let (s, t) = (at(short.a), at(short.b));
        let gap = (s.min(t) - length).max(-s.max(t));
        let is_on = long.is_on(short.a, tol) && long.is_on(short.b, tol);
        is_on && gap >= 0.0 && gap <= ROUND * short.length()
    }
}

/// The straight strokes as lines, and each run of dashes as one more line.
pub(super) fn lines(
    strokes: &[Stroke],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<Line>, ChainError> {
    let mut lines: Vec<Line> = Vec::new();
    for (i, stroke) in strokes.iter().enumerate() {
        let piece = &stroke.piece;
        if piece.shape == Shape::Line && dist(piece.a, piece.b) > tol {
            lines.push(Line::of(piece.a, piece.b, vec![i]));
        }
    }
    let mut sets = Sets::new(lines.len());
    pairs(&mut lines, ROUND, work, |i, j, p, q| {
        if p.goes_on_in(q, tol) {
            sets.union(i, j);
        }
    })?;
    let mut runs: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..lines.len() {
        runs.entry(sets.find(i)).or_default().push(i);
    }
    for run in runs.into_values().filter(|run| run.len() > 1) {
        let dashes: Vec<&Line> = run.iter().filter_map(|&i| lines.get(i)).collect();
        let Some(first) = dashes.first() else {
            continue;
        };
        let u = sub(first.b, first.a);
        let at = |p: &Point2| dot(*p, u);
        let ends = dashes.iter().flat_map(|line| [line.a, line.b]);
        let a = ends.clone().min_by(|p, q| at(p).total_cmp(&at(q)));
        let b = ends.max_by(|p, q| at(p).total_cmp(&at(q)));
        let of = dashes.iter().flat_map(|line| line.of.iter().copied());
        let of: Vec<usize> = of.collect();
        let (Some(a), Some(b)) = (a, b) else {
            continue;
        };
        for i in run {
            if let Some(line) = lines.get_mut(i) {
                line.is_whole = false;
            }
        }
        lines.push(Line::of(a, b, of));
    }
    Ok(lines)
}

/// Calls `pair` for each two lines whose boxes stand near each other: the first one, longer by
/// `wider` times its length, reaches the second one in x and in y.
pub(super) fn pairs(
    lines: &mut [Line],
    wider: f64,
    work: &mut Budget,
    mut pair: impl FnMut(usize, usize, &Line, &Line),
) -> Result<(), ChainError> {
    lines.sort_by(|p, q| p.lo.x.total_cmp(&q.lo.x));
    for (i, p) in lines.iter().enumerate() {
        let reach = wider * p.length();
        for (j, q) in lines.iter().enumerate().skip(i + 1) {
            work.spend(1)?;
            if q.lo.x > p.hi.x + reach {
                break;
            }
            if q.lo.y <= p.hi.y + reach && q.hi.y >= p.lo.y - reach {
                pair(i, j, p, q);
            }
        }
    }
    Ok(())
}
