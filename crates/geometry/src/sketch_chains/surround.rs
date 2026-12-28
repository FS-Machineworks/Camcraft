//! Which closed chains stand inside a broken outline (#9580). The nesting is read over the closed
//! chains only, so an outline that is open or lost does not count: a hole inside it reads as an
//! outer boundary. This module says for which chains that can be so.
//!
//! A chain is inside when, from most of its points, the broken pieces cover more than half of all
//! directions. That holds for each outline round the point that one straight line would close: the
//! line itself covers less than a half turn. A dimension line beside the chain covers less.
//!
//! Two crossed centre lines can cover more. So a chain that reads as inside is read again without
//! the marks on it (`marks`), and it is unsure only when it still reads as inside.
//!
//! - A chain with no closed loop round it counts all the broken pieces of the drawing together, so
//!   an outline that is open in many places is found.
//! - A chain that has a closed loop round it counts one broken outline at a time: pieces whose ends
//!   stand near each other (`outline`), and sides whose open corners are short beside the sides
//!   (`far`, #9675). The bend lines of a good sheet thus do not make its holes unsure.
//!
//! An outline that lost a whole piece can cover less than a half turn. So a chain that does not read
//! as inside is also read against each outline at its size before the loss (`lost`, #9642).
//!
//! Provenance: our own reading of the angle that a segment subtends at a point (plane geometry,
//! textbook material); no vendor material.

use super::curve::{cross, dist, dot, sub};
use super::far::far_outlines;
use super::lost::wholes;
use super::marks::Ring;
use super::outline::{Outline, outlines};
use super::{Budget, ChainError, ChainId, SketchChains, WORK_LIMIT};
use crate::drawing::LayeredEntity as LayeredPrimitive;
use crate::geo2d::Point2;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// The points of a chain that are read.
const POINTS: usize = 8;
/// The steps that one drawing may read, all points together.
const STEP_LIMIT: u64 = 50_000_000;

/// The closed chains of a drawing whose nesting is not sure, because a broken outline can stand
/// round them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnsureRoles {
    inside: BTreeMap<ChainId, Broken>,
    /// Why the drawing could not be read. Then no nesting is sure.
    unread: Option<ChainError>,
}

/// Why the nesting of a chain is not sure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unsure<'a> {
    /// A broken outline stands round it: its layer, and a place on it in millimetres (the fault,
    /// or a free end).
    Inside { layer: &'a str, at: Point2 },
    /// The drawing is too large to say.
    Unread(&'a ChainError),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Broken {
    pub layer: String,
    pub at: Point2,
}

impl UnsureRoles {
    /// Whether the nesting of each closed chain is sure.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inside.is_empty() && self.unread.is_none()
    }

    /// Why the nesting of the closed chain `id` is not sure; `None` when it is.
    #[must_use]
    pub fn of(&self, id: ChainId) -> Option<Unsure<'_>> {
        if let Some(error) = &self.unread {
            return Some(Unsure::Unread(error));
        }
        let broken = self.inside.get(&id)?;
        Some(Unsure::Inside {
            layer: &broken.layer,
            at: broken.at,
        })
    }
}

/// The unsure closed chains of `chains`, which `chain` made of `primitives` with `tol`.
#[must_use]
pub fn unsure_roles(
    primitives: &[LayeredPrimitive],
    chains: &SketchChains,
    tol: f64,
) -> UnsureRoles {
    if chains.closed.is_empty() || (chains.open.is_empty() && chains.rejected.is_empty()) {
        return UnsureRoles::default();
    }
    match read(primitives, chains, tol) {
        Ok(inside) => UnsureRoles {
            inside,
            unread: None,
        },
        Err(error) => UnsureRoles {
            inside: BTreeMap::new(),
            unread: Some(error),
        },
    }
}

fn read(
    primitives: &[LayeredPrimitive],
    chains: &SketchChains,
    tol: f64,
) -> Result<BTreeMap<ChainId, Broken>, ChainError> {
    let outlines = outlines(primitives, chains, tol)?;
    let mut out = BTreeMap::new();
    // The widest outline gives the name when all of them together stand round a chain.
    let Some(widest) = outlines.iter().max_by(|p, q| p.size().total_cmp(&q.size())) else {
        return Ok(out);
    };
    let mut all = Outline::new(widest.name.clone());
    for piece in outlines.iter().flat_map(|outline| &outline.pieces.all) {
        all.add(piece);
    }
    let mut budget = Budget(STEP_LIMIT);
    let mut work = Budget(WORK_LIMIT);
    // For a chain that has a closed loop round it: each outline, then the sides far from each other.
    let mut one_by_one = outlines;
    let far = far_outlines(&one_by_one, chains, tol, &mut work)?;
    one_by_one.extend(far);
    // The marks of all parts, read when the first chain asks for them.
    let mut of_parts: Option<Vec<bool>> = None;
    let rings: Vec<Ring> = chains.closed.iter().map(Ring::of).collect();
    let number: BTreeMap<ChainId, usize> = (chains.closed.iter().map(|c| c.id)).zip(0..).collect();
    let wholes = wholes(&one_by_one, tol, &mut work)?;
    for (at, (chain, ring)) in chains.closed.iter().zip(&rings).enumerate() {
        let has_loop = chain.nesting.as_ref().is_ok_and(|n| n.depth > 0);
        let round = if has_loop {
            &one_by_one[..]
        } else {
            std::slice::from_ref(&all)
        };
        work.spend(round.len())?;
        for outline in round {
            if !outline.is_round(ring, &[], &mut budget)? {
                continue;
            }
            let mut marks = outline.pieces.marks_on(ring, &mut work)?;
            if has_loop {
                // Alone, the lines of one centre mark go round nothing.
                if outline.pieces.is_star(tol) {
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
            if outline.is_round(ring, &marks, &mut budget)? {
                out.insert(chain.id, outline.name.clone());
                break;
            }
        }
        if out.contains_key(&chain.id) {
            continue;
        }
        let parent = chain.nesting.as_ref().ok().and_then(|n| n.parent);
        let parent = parent.and_then(|id| number.get(&id).copied());
        work.spend(wholes.len())?;
        for whole in &wholes {
            if whole.is_round(at, parent, &rings, tol, &mut work)? {
                out.insert(chain.id, whole.name().clone());
                break;
            }
        }
    }
    Ok(out)
}

/// For each piece of `all`: whether it is a mark of a part, that is a closed chain with no loop
/// round it. No such chain stands inside another one, so these pieces are round none of them.
fn marks_of_parts(
    all: &Outline,
    chains: &SketchChains,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    let mut out = vec![false; all.pieces.all.len()];
    for chain in &chains.closed {
        if chain.nesting.as_ref().is_ok_and(|n| n.depth == 0) {
            all.pieces.add_marks_of(&Ring::of(chain), &mut out, work)?;
        }
    }
    Ok(out)
}

impl Outline {
    /// Whether `ring` stands inside this outline: most of its points do. A point between an arc
    /// and its straight step can read wrong, so one point does not decide. The pieces with
    /// `marks` do not count; an empty list counts all.
    fn is_round(
        &self,
        ring: &Ring,
        marks: &[bool],
        budget: &mut Budget,
    ) -> Result<bool, ChainError> {
        // A point outside the box sees it within a half turn.
        let beside = self.lo.x >= ring.hi.x
            || self.hi.x <= ring.lo.x
            || self.lo.y >= ring.hi.y
            || self.hi.y <= ring.lo.y;
        if beside {
            return Ok(false);
        }
        let every = ring.pts.len().div_ceil(POINTS).max(1);
        let (mut inside, mut read) = (0usize, 0usize);
        for &p in ring.pts.iter().step_by(every) {
            read += 1;
            let boxed = self.lo.x < p.x && p.x < self.hi.x && self.lo.y < p.y && p.y < self.hi.y;
            if boxed {
                budget.spend(self.pieces.steps.len())?;
                inside += usize::from(self.covers_half(p, marks));
            }
        }
        Ok(2 * inside > read)
    }

    /// Whether the outline covers more than half of the directions from `p`.
    fn covers_half(&self, p: Point2, marks: &[bool]) -> bool {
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
