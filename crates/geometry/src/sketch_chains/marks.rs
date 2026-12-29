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
//! No proof is read for a piece that can be a side together with other open pieces: each proof takes a
//! `Loose`, and only `gate` makes one.
//!
//! Provenance: our own reading of plane geometry (segment intersection, sweep over sorted ends:
//! textbook material); no vendor material.

use super::connect::{Sets, clusters};
use super::curve::{Piece, cross, dist, dot, sub};
use super::gate::{Gate, Loose, Regions, loose_run};
use super::line::{Line, ROUND, lines, pairs};
use super::outline::LINK;
use super::ring::{Ring, along, bounds};
use super::stroke::{Stroke, steps};
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::collections::BTreeMap;

/// The largest cosine between the two lines of a centre mark.
const SQUARE: f64 = 0.01;
/// A centre line passes the middle of its chain this near, and goes past the rim on its two sides
/// by lengths that differ by this at most, as a part of the length in the chain.
const MIDDLE: f64 = 0.02;
/// A run of pieces shorter than this in all (mm) can be a speck.
const SPECK: f64 = 2.0;
/// No other open piece ends within this many times the length of a speck.
const ALONE: f64 = 3.0;

/// For each stroke: whether it is a mark.
pub(super) fn marks(
    strokes: &[Stroke],
    rings: &[Ring],
    regions: &Regions,
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    let mut out = specks(strokes, rings, tol, work)?;
    let mut lines = lines(strokes, tol, work)?;
    lines.sort_by(|p, q| p.lo.x.total_cmp(&q.lo.x));
    let mut gate = Gate::of(strokes, &lines, work, tol)?;
    let prove = |out: &mut Vec<bool>, line: &Line| {
        for &i in &line.of {
            if let Some(slot) = out.get_mut(i) {
                *slot = true;
            }
        }
    };
    let (crossed, equal) = crossed(&mut lines, &gate, tol, work)?;
    for (line, _) in lines.iter().zip(equal).filter(|(_, good)| *good) {
        prove(&mut out, line);
    }
    let known = (out.as_slice(), crossed.as_slice());
    gate.read_round((strokes, &lines, rings), regions, known, tol, work)?;
    for (i, line) in lines.iter().enumerate() {
        for ring in rings {
            work.spend(1)?;
            if !ring.meets((line.lo, line.hi), LINK) {
                continue;
            }
            work.spend(4 * ring.pts.len())?;
            let bend = gate.loose(i, line, false);
            let centre = gate.loose(i, line, true);
            if bend.is_some_and(|line| is_bend_of(&line, ring))
                || centre.is_some_and(|line| is_centre_line_of(&line, ring, tol))
            {
                prove(&mut out, line);
                break;
            }
        }
    }
    Ok(out)
}

/// Whether the two lines cross at a right angle in the middle of both.
fn is_cross(p: &Loose<Line>, q: &Loose<Line>, tol: f64) -> bool {
    let (u, v) = (sub(p.b, p.a), sub(q.b, q.a));
    dist(p.middle(), q.middle()) <= 2.0 * tol && dot(u, v).abs() <= SQUARE * p.length() * q.length()
}

/// Whether the two lines of a cross are one centre mark.
fn is_mark(p: &Loose<Line>, q: &Loose<Line>, tol: f64) -> bool {
    is_cross(p, q, tol) && (p.length() - q.length()).abs() <= 4.0 * tol
}

fn is_bend_of(line: &Loose<Line>, ring: &Ring) -> bool {
    let middle = line.middle();
    ring.is_near(line.a, LINK)
        && ring.is_near(line.b, LINK)
        && !ring.is_near(middle, LINK)
        && ring.contains(middle)
}

fn is_centre_line_of(line: &Loose<Line>, ring: &Ring, tol: f64) -> bool {
    let (u, length) = (sub(line.b, line.a), line.length());
    let cuts = ring.cuts(line.a, line.b);
    let first = cuts.iter().copied().fold(f64::INFINITY, f64::min);
    let last = cuts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let inside = (last - first) * length;
    let (before, after) = (first * length, (1.0 - last) * length);
    inside > tol
        && cross(u, sub(ring.middle, line.a)).abs() <= (MIDDLE * inside + tol) * length
        && (before - after).abs() <= MIDDLE * inside + tol
        && before.max(after) <= ROUND * 0.5 * inside
        && ring.contains(along(line.a, line.b, 0.5 * (first + last)))
}

/// For each line: whether another one crosses it in the middle of both, and whether the two are a
/// centre mark. `lines` are sorted by the lower end of their boxes, as `pairs` leaves them, so that
/// their numbers stay the same.
fn crossed(
    lines: &mut [Line],
    gate: &Gate,
    tol: f64,
    work: &mut Budget,
) -> Result<(Vec<bool>, Vec<bool>), ChainError> {
    let (mut crossed, mut equal) = (vec![false; lines.len()], vec![false; lines.len()]);
    pairs(lines, 0.0, work, |i, j, p, q| {
        let (Some(p), Some(q)) = (gate.with_free_ends(i, p), gate.with_free_ends(j, q)) else {
            return;
        };
        let (is_cross, is_mark) = (is_cross(&p, &q, tol), is_mark(&p, &q, tol));
        for at in [i, j] {
            for (out, is_so) in [(&mut crossed, is_cross), (&mut equal, is_mark)] {
                if let Some(slot) = out.get_mut(at) {
                    *slot |= is_so;
                }
            }
        }
    })?;
    Ok((crossed, equal))
}

/// For each stroke: whether it is a part of a speck.
fn specks(
    strokes: &[Stroke],
    rings: &[Ring],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    let items: Vec<(usize, Piece)> = strokes.iter().map(|s| (s.of, s.piece)).collect();
    let mut sets = Sets::new(items.len());
    for ends in clusters(&items, LINK, work)?.members {
        if let Some((first, rest)) = ends.split_first() {
            rest.iter().for_each(|end| sets.union(first / 2, end / 2));
        }
    }
    let run: Vec<usize> = (0..items.len()).map(|i| sets.find(i)).collect();
    let mut length = vec![0.0; items.len()];
    let mut pts: BTreeMap<usize, Vec<Point2>> = BTreeMap::new();
    for ((_, piece), &run) in items.iter().zip(&run) {
        let steps = steps(piece);
        let own: f64 = steps.iter().map(|&(a, b)| dist(a, b)).sum();
        if let Some(sum) = length.get_mut(run) {
            *sum += own;
        }
        let ends = steps.iter().flat_map(|&(a, b)| [a, b]);
        pts.entry(run).or_default().extend(ends);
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
    // A very small outline with a gap is no speck.
    for (&run, pts) in &pts {
        let Some(slot) = small.get_mut(run).filter(|small| **small) else {
            continue;
        };
        let bounds = bounds(pts);
        for ring in rings {
            work.spend(1)?;
            if ring.size() < SPECK && ring.meets(bounds, 0.0) {
                *slot &= loose_run(pts, ring, tol, work)?.is_some();
            }
        }
    }
    let speck = |run: &usize| small.get(*run).copied().unwrap_or(false);
    Ok(run.iter().map(speck).collect())
}
