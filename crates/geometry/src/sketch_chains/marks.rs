//! Which open pieces are marks and no side of a broken outline (#9580, #9675). An open piece is
//! harmless only with a proof from this list. Each other open piece can be a side. The list is
//! closed: a new kind of mark needs a new proof here, and a drawing that fails it is refused.
//!
//! 1. A centre mark: two lines of one length that cross at a right angle in the middle of both. Two
//!    sides of an outline do not cross.
//! 2. A bend line: its two ends stand on the rim of one closed chain, and its middle is inside of
//!    this chain and away from the rim.
//! 3. The centre line of one closed chain: it goes through the middle of the chain, and goes past
//!    the rim by the same short length on its two sides.
//! 4. A speck: a run of pieces shorter than 2 mm in all, with no other open piece near it, as a
//!    stroke of an engraved text is.
//!
//! Two more proofs hold for one chain only, and are in `reach`: a line along the rim of the chain,
//! and a dimension that stands on the two sides of the chain.
//!
//! A line that is drawn as dashes is read as one line too. The gap between two dashes is at most as
//! long as the shorter one.
//!
//! Provenance: our own reading of plane geometry (segment intersection, sweep over sorted boxes:
//! textbook material); no vendor material.

use super::connect::{Sets, clusters};
use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::outline::LINK;
use super::ring::{Ring, along};
use super::stroke::{Stroke, steps};
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::collections::BTreeMap;

/// The largest cosine between the two lines of a centre mark.
const SQUARE: f64 = 0.01;
/// A centre line passes the middle of its chain this near, and goes past the rim on its two sides
/// by lengths that differ by this at most, as a part of the length in the chain.
const MIDDLE: f64 = 0.02;
/// The margin on a limit that a good drawing reaches exactly.
const ROUND: f64 = 1.01;
/// A run of pieces shorter than this in all (mm) can be a speck.
const SPECK: f64 = 2.0;
/// No other open piece ends within this many times the length of a speck.
const ALONE: f64 = 3.0;

/// For each stroke: whether it is a mark.
pub(super) fn marks(
    strokes: &[Stroke],
    rings: &[Ring],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    let mut out = specks(strokes, work)?;
    let mut lines: Vec<Line> = Vec::new();
    for (i, stroke) in strokes.iter().enumerate() {
        let long = dist(stroke.piece.a, stroke.piece.b) > tol;
        if stroke.piece.shape == Shape::Line && long && out.get(i) == Some(&false) {
            lines.push(Line::of(stroke.piece.a, stroke.piece.b, vec![i]));
        }
    }
    let dashed = dashed(&mut lines, tol, work)?;
    lines.extend(dashed);
    let mut good = crossed(&mut lines, tol, work)?;
    for (line, good) in lines.iter().zip(&mut good) {
        for ring in rings {
            work.spend(1)?;
            if *good {
                break;
            }
            if ring.meets((line.lo, line.hi), LINK) {
                work.spend(4 * ring.pts.len())?;
                *good = line.is_bend_of(ring) || line.is_centre_line_of(ring, tol);
            }
        }
    }
    for (line, _) in lines.iter().zip(good).filter(|(_, good)| *good) {
        for &i in &line.of {
            if let Some(slot) = out.get_mut(i) {
                *slot = true;
            }
        }
    }
    Ok(out)
}

/// A straight line, with its box and the strokes that it is made of.
struct Line {
    a: Point2,
    b: Point2,
    lo: Point2,
    hi: Point2,
    of: Vec<usize>,
}

impl Line {
    fn of(a: Point2, b: Point2, of: Vec<usize>) -> Line {
        let (lo, hi) = Piece::line(a, b).bounds();
        Line { a, b, lo, hi, of }
    }

    fn length(&self) -> f64 {
        dist(self.a, self.b)
    }

    fn middle(&self) -> Point2 {
        along(self.a, self.b, 0.5)
    }

    /// Whether the two lines are one centre mark.
    fn is_mark_with(&self, other: &Line, tol: f64) -> bool {
        let (u, v) = (sub(self.b, self.a), sub(other.b, other.a));
        let (p, q) = (self.length(), other.length());
        dist(self.middle(), other.middle()) <= 2.0 * tol
            && (p - q).abs() <= 4.0 * tol
            && dot(u, v).abs() <= SQUARE * p * q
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
        let on = |p: Point2| cross(u, sub(p, long.a)).abs() <= tol * length;
        let (s, t) = (at(short.a), at(short.b));
        let gap = (s.min(t) - length).max(-s.max(t));
        on(short.a) && on(short.b) && gap >= 0.0 && gap <= ROUND * short.length()
    }

    fn is_bend_of(&self, ring: &Ring) -> bool {
        let middle = self.middle();
        ring.is_near(self.a, LINK)
            && ring.is_near(self.b, LINK)
            && !ring.is_near(middle, LINK)
            && ring.contains(middle)
    }

    fn is_centre_line_of(&self, ring: &Ring, tol: f64) -> bool {
        let (u, length) = (sub(self.b, self.a), self.length());
        let cuts = ring.cuts(self.a, self.b);
        let first = cuts.iter().copied().fold(f64::INFINITY, f64::min);
        let last = cuts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let inside = (last - first) * length;
        let (before, after) = (first * length, (1.0 - last) * length);
        inside > tol
            && cross(u, sub(ring.middle, self.a)).abs() <= (MIDDLE * inside + tol) * length
            && (before - after).abs() <= MIDDLE * inside + tol
            && before.max(after) <= ROUND * 0.5 * inside
            && ring.contains(along(self.a, self.b, 0.5 * (first + last)))
    }
}

/// Calls `pair` for each two lines whose boxes stand near each other: the first one, longer by
/// `wider` times its length, reaches the second one in x and in y.
fn pairs(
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

/// The lines that two or more of `lines` make as dashes.
fn dashed(lines: &mut [Line], tol: f64, work: &mut Budget) -> Result<Vec<Line>, ChainError> {
    let mut sets = Sets::new(lines.len());
    pairs(lines, ROUND, work, |i, j, p, q| {
        if p.goes_on_in(q, tol) {
            sets.union(i, j);
        }
    })?;
    let mut runs: BTreeMap<usize, Vec<&Line>> = BTreeMap::new();
    for (i, line) in lines.iter().enumerate() {
        runs.entry(sets.find(i)).or_default().push(line);
    }
    let run = |run: Vec<&Line>| {
        let first = *run.first().filter(|_| run.len() > 1)?;
        let u = sub(first.b, first.a);
        let ends = run.iter().flat_map(|line| [line.a, line.b]);
        let at = |p: &Point2| dot(*p, u);
        let a = ends.clone().min_by(|p, q| at(p).total_cmp(&at(q)))?;
        let b = ends.max_by(|p, q| at(p).total_cmp(&at(q)))?;
        let of = run.iter().flat_map(|line| line.of.iter().copied());
        Some(Line::of(a, b, of.collect()))
    };
    Ok(runs.into_values().filter_map(run).collect())
}

/// For each line: whether it is one of the two lines of a centre mark.
fn crossed(lines: &mut [Line], tol: f64, work: &mut Budget) -> Result<Vec<bool>, ChainError> {
    let mut out = vec![false; lines.len()];
    pairs(lines, 0.0, work, |i, j, p, q| {
        if p.is_mark_with(q, tol) {
            for at in [i, j] {
                if let Some(slot) = out.get_mut(at) {
                    *slot = true;
                }
            }
        }
    })?;
    Ok(out)
}

/// For each stroke: whether it is a part of a speck.
fn specks(strokes: &[Stroke], work: &mut Budget) -> Result<Vec<bool>, ChainError> {
    let items: Vec<(usize, Piece)> = strokes.iter().map(|s| (s.of, s.piece)).collect();
    let mut sets = Sets::new(items.len());
    for ends in clusters(&items, LINK, work)?.members {
        if let Some((first, rest)) = ends.split_first() {
            rest.iter().for_each(|end| sets.union(first / 2, end / 2));
        }
    }
    let run: Vec<usize> = (0..items.len()).map(|i| sets.find(i)).collect();
    let mut length = vec![0.0; items.len()];
    for ((_, piece), &run) in items.iter().zip(&run) {
        let own: f64 = steps(piece).iter().map(|&(a, b)| dist(a, b)).sum();
        if let Some(sum) = length.get_mut(run) {
            *sum += own;
        }
    }
    let long = |run: usize| length.get(run).copied().unwrap_or(f64::INFINITY);
    let mut small: Vec<bool> = length.iter().map(|&l| l < SPECK).collect();
    let mut ends: Vec<(Point2, usize)> = items
        .iter()
        .zip(&run)
        .flat_map(|((_, piece), &run)| [(piece.a, run), (piece.b, run)])
        .collect();
    ends.sort_by(|p, q| p.0.x.total_cmp(&q.0.x));
    // A speck has no neighbour, seen from each of the two.
    let widest = ALONE * SPECK;
    for (k, &(p, i)) in ends.iter().enumerate() {
        for &(q, j) in ends.iter().skip(k + 1) {
            work.spend(1)?;
            if q.x - p.x > widest {
                break;
            }
            let apart = dist(p, q);
            for run in [i, j] {
                if i != j
                    && apart <= ALONE * long(run)
                    && let Some(slot) = small.get_mut(run)
                {
                    *slot = false;
                }
            }
        }
    }
    let speck = |run: &usize| small.get(*run).copied().unwrap_or(false);
    Ok(run.iter().map(speck).collect())
}
