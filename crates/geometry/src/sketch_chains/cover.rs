//! The first reading of the broken outlines (#9580), as the second condition of `surround` (#9675): a
//! chain is sure only when the proofs of `surround` and this reading both say so. The proofs repair a
//! wrong side, and no chain that was refused before them gets a side from them.
//!
//! A chain is inside when, from its rim, the open pieces cover more than half of all directions. That
//! holds for each outline round the point that one straight line would close: the line itself covers
//! less than a half turn. A dimension line beside the chain covers less.
//!
//! Two crossed centre lines can cover more. So a chain that reads as inside is read again without the
//! marks on it (`cover_marks`), and it is unsure only when it still reads as inside.
//!
//! - A chain with no closed loop round it counts all the open pieces of the drawing together, so an
//!   outline that is open in many places is found.
//! - A chain that has a closed loop round it counts one broken outline at a time: pieces whose ends
//!   stand near each other. The bend lines of a good sheet thus do not make its holes unsure.
//!
//! The first reading asked most of eight points of the rim, from the start of the chain. On an arc these
//! points move when the drawing is turned. So here the count starts at each point one time, and the points
//! of a circle stand in the same places of the drawing at each angle.
//!
//! Provenance: our own reading of the angle that a segment subtends at a point (plane geometry,
//! textbook material); no vendor material.

use super::cover_marks::{Pieces, Rim};
use super::curve::{cross, dist, dot, sub};
use super::outline::Outline;
use super::ring::bounds;
use super::stroke::steps;
use super::{Budget, ChainError, ChainId, SketchChains, WORK_LIMIT};
use crate::geo2d::Point2;
use std::f64::consts::{PI, TAU};

/// The points of a chain that are read together.
const POINTS: usize = 8;
/// The steps that one drawing may read for the first points of all chains, and again for all other
/// points.
const STEP_LIMIT: u64 = 50_000_000;

/// Finds each chain that one of `outlines`, or all of them together, can stand round, and gives it to
/// `found` with the number of the outline: `None` is all of them. The chains that `is_known` names are
/// not read.
pub(super) fn covered(
    chains: &SketchChains,
    outlines: &[Outline],
    tol: f64,
    is_known: impl Fn(ChainId) -> bool,
    mut found: impl FnMut(ChainId, Option<usize>),
) -> Result<(), ChainError> {
    if outlines.is_empty() {
        return Ok(());
    }
    let one = |outline: &Outline| {
        let mut cover = Cover::default();
        cover.add(outline);
        cover
    };
    let each: Vec<Cover> = outlines.iter().map(one).collect();
    let mut all = Cover::default();
    outlines.iter().for_each(|outline| all.add(outline));
    let mut reader = Reader {
        few: Budget(STEP_LIMIT),
        many: Budget(STEP_LIMIT),
    };
    let mut work = Budget(WORK_LIMIT);
    // The marks of all parts, read when the first chain asks for them.
    let mut of_parts: Option<Vec<bool>> = None;
    for chain in chains.closed.iter().filter(|chain| !is_known(chain.id)) {
        let rim = Rim::of(chain);
        let has_loop = chain.nesting.as_ref().is_ok_and(|n| n.depth > 0);
        let round = if has_loop {
            &each[..]
        } else {
            std::slice::from_ref(&all)
        };
        work.spend(round.len())?;
        for (number, cover) in round.iter().enumerate() {
            if !reader.is_round(cover, &rim, &[])? {
                continue;
            }
            let mut marks = cover.pieces.marks_on(&rim, &mut work)?;
            if has_loop {
                // Alone, the lines of one centre mark go round nothing.
                if cover.pieces.is_star(tol) {
                    continue;
                }
            } else {
                // The parts beside this one have their own marks.
                let parts = match of_parts.take() {
                    Some(parts) => parts,
                    None => marks_of_parts(&all, chains, &mut work)?,
                };
                for (mark, part) in marks.iter_mut().zip(&parts) {
                    *mark |= part;
                }
                of_parts = Some(parts);
            }
            if reader.is_round(cover, &rim, &marks)? {
                found(chain.id, has_loop.then_some(number));
                break;
            }
        }
    }
    Ok(())
}

/// For each piece of `all`: whether it is a mark of a part, that is a closed chain with no loop
/// round it. No such chain stands inside another one, so these pieces are round none of them.
fn marks_of_parts(
    all: &Cover,
    chains: &SketchChains,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    let mut out = vec![false; all.pieces.all.len()];
    for chain in &chains.closed {
        if chain.nesting.as_ref().is_ok_and(|n| n.depth == 0) {
            all.pieces.add_marks_of(&Rim::of(chain), &mut out, work)?;
        }
    }
    Ok(out)
}

/// The budgets of the points: a drawing over the first one can not be read.
struct Reader {
    few: Budget,
    many: Budget,
}

impl Reader {
    /// Whether `rim` stands inside `cover`: most of eight points of it do, from one of the places at
    /// which the count can start. The pieces with `marks` do not count; an empty list counts all.
    fn is_round(&mut self, cover: &Cover, rim: &Rim, marks: &[bool]) -> Result<bool, ChainError> {
        // A point outside the box sees it within a half turn.
        let (lo, hi) = (cover.lo, cover.hi);
        if lo.x >= rim.hi.x || hi.x <= rim.lo.x || lo.y >= rim.hi.y || hi.y <= rim.lo.y {
            return Ok(false);
        }
        let is_in = |p: &Point2| lo.x < p.x && p.x < hi.x && lo.y < p.y && p.y < hi.y;
        let every = rim.pts.len().div_ceil(POINTS).max(1);
        let read = rim.pts.len().div_ceil(every);
        let steps = cover.pieces.steps.len();
        let mut inside = 0usize;
        for &p in rim.pts.iter().step_by(every).filter(|p| is_in(p)) {
            self.few.spend(steps)?;
            inside += usize::from(cover.is_half_covered(p, marks));
        }
        if 2 * inside > read {
            return Ok(true);
        }

        let (pts, closer) = rim.fixed(cover.middle());
        let mut is_inside = Vec::with_capacity(pts.len());
        for p in &pts {
            // A drawing too large for all points keeps the reading of the first ones.
            if is_in(p) && self.many.spend(steps).is_err() {
                return Ok(false);
            }
            is_inside.push(is_in(p) && cover.is_half_covered(*p, marks));
        }
        let n = pts.len();
        let at = |i: usize| is_inside.get(i % n) == Some(&true);
        // A point of the first reading can stand between two of the closer ones.
        let is_near = |i: usize| at(i) || (closer > 1 && (at(i + 1) || at(i + n - 1)));
        let is_most = |start: usize| {
            let own = (0..read).map(|k| start + k * every * closer);
            2 * own.filter(|&i| is_near(i)).count() > read
        };
        Ok((0..n).any(is_most))
    }
}

/// Open pieces as straight steps, with their box.
#[derive(Default)]
struct Cover {
    pieces: Pieces,
    lo: Point2,
    hi: Point2,
}

impl Cover {
    fn add(&mut self, outline: &Outline) {
        for piece in &outline.pieces {
            let number = self.pieces.all.len();
            let (mut lo, mut hi) = piece.bounds();
            if number > 0 {
                (lo, hi) = bounds(&[lo, hi, self.lo, self.hi]);
            }
            (self.lo, self.hi) = (lo, hi);
            self.pieces.all.push(*piece);
            let own = steps(piece).into_iter().map(|(a, b)| (number, a, b));
            self.pieces.steps.extend(own);
        }
    }

    /// The mean of the ends of all steps.
    fn middle(&self) -> Point2 {
        let ends = self.pieces.steps.iter().flat_map(|&(_, a, b)| [a, b]);
        let part = 0.5 / self.pieces.steps.len().max(1) as f64;
        ends.fold(Point2::default(), |sum, p| {
            Point2::new(sum.x + part * p.x, sum.y + part * p.y)
        })
    }

    /// Whether the pieces cover more than half of the directions from `p`.
    fn is_half_covered(&self, p: Point2, marks: &[bool]) -> bool {
        let steps = &self.pieces.steps;
        let mut covered: Vec<(f64, f64)> = Vec::with_capacity(steps.len() + 1);
        for &(piece, a, b) in steps {
            if marks.get(piece).copied().unwrap_or(false) {
                continue;
            }
            let (u, v) = (sub(a, p), sub(b, p));
            // A step through the point itself has no side: it covers nothing.
            if cross(u, v).abs() <= 1e-6 * dist(a, b) {
                continue;
            }
            let turn = cross(u, v).atan2(dot(u, v));
            let first = if turn < 0.0 { v } else { u };
            let from = first.y.atan2(first.x).rem_euclid(TAU);
            let to = from + turn.abs();
            covered.push((from, to.min(TAU)));
            if to > TAU {
                covered.push((0.0, to - TAU));
            }
        }
        covered.sort_by(|p, q| p.0.total_cmp(&q.0));
        let (mut sum, mut end) = (0.0, 0.0f64);
        for (from, to) in covered {
            sum += (to - from.max(end)).max(0.0);
            end = end.max(to);
        }
        sum > PI + 1e-9
    }
}
