//! The broken outlines of a drawing (#9580): its open chains and its lost pieces, in sets whose ends
//! meet or stand near each other, each as straight steps.
//!
//! Provenance: our own reading of our own sketch chains; the steps along an arc are textbook plane
//! geometry; no vendor material.

use super::connect::{Sets, clusters};
use super::curve::{Piece, Shape, dist};
use super::faults::place;
use super::marks::Pieces;
use super::surround::Broken;
use super::{Budget, ChainError, SketchChains, WORK_LIMIT};
use crate::drawing::LayeredEntity as LayeredPrimitive;
use crate::geo2d::Point2;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// Free ends that stand within this distance (mm) belong to one broken outline.
pub(super) const LINK: f64 = 1.0;
/// The largest turn of one straight step along an arc.
const STEP: f64 = PI / 18.0;

/// The broken outlines of the drawing: its open chains and its lost pieces, in sets whose ends
/// meet or stand near each other.
pub(super) fn outlines(
    primitives: &[LayeredPrimitive],
    chains: &SketchChains,
    tol: f64,
) -> Result<Vec<Outline>, ChainError> {
    // One part for each open chain, lost component and lost short piece.
    let mut parts: Vec<(Broken, Vec<Piece>)> = Vec::new();
    // The pieces that can join two parts: an open chain counts as one line from end to end.
    let mut joints: Vec<(usize, Piece)> = Vec::new();
    for open in &chains.open {
        let pieces = open
            .segments
            .iter()
            .map(|s| Piece::from_primitive(s.primitive, &s.curve))
            .collect::<Result<_, _>>()?;
        joints.push((parts.len(), Piece::line(open.start, open.end)));
        let layer = open.layer.clone();
        let at = open.start;
        parts.push((Broken { layer, at }, pieces));
    }
    for rejected in &chains.rejected {
        if matches!(
            rejected.error,
            ChainError::DuplicatePrimitive { .. } | ChainError::DuplicateChain { .. }
        ) {
            continue;
        }
        let pieces = rejected
            .primitives
            .iter()
            .filter_map(|&i| {
                primitives
                    .get(i)
                    .map(|p| Piece::from_primitive(i, &p.primitive))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let Some(first) = pieces.first() else {
            continue;
        };
        joints.extend(pieces.iter().map(|&piece| (parts.len(), piece)));
        let layer = rejected.layer.clone();
        let at = place(&rejected.error, first);
        parts.push((Broken { layer, at }, pieces));
    }

    let mut budget = Budget(WORK_LIMIT);
    let mut sets = Sets::new(parts.len());
    let mut join = |parts: &mut dyn Iterator<Item = usize>| {
        if let Some(first) = parts.next() {
            parts.for_each(|other| sets.union(first, other));
        }
    };
    let mut free = Vec::new();
    for ends in clusters(&joints, tol, &mut budget)?.members {
        if let [end] = ends.as_slice()
            && let Some(&(part, piece)) = joints.get(end / 2)
        {
            let at = if end.is_multiple_of(2) {
                piece.a
            } else {
                piece.b
            };
            free.push((part, Piece::line(at, at)));
        }
        join(&mut ends.iter().filter_map(|&end| Some(joints.get(end / 2)?.0)));
    }
    for ends in clusters(&free, LINK, &mut budget)?.members {
        join(&mut ends.iter().filter_map(|&end| Some(free.get(end / 2)?.0)));
    }

    let mut ends_of: Vec<Vec<Point2>> = vec![Vec::new(); parts.len()];
    for &(part, end) in &free {
        if let Some(ends) = ends_of.get_mut(part) {
            ends.push(end.a);
        }
    }
    // The first part of a set names it.
    let mut out: BTreeMap<usize, Outline> = BTreeMap::new();
    for (i, ((name, pieces), ends)) in parts.into_iter().zip(ends_of).enumerate() {
        let outline = out
            .entry(sets.find(i))
            .or_insert_with(|| Outline::new(name));
        for piece in &pieces {
            outline.add(piece);
        }
        outline.free.extend(ends);
    }
    Ok(out.into_values().collect())
}

/// One broken outline as straight steps, with its box.
pub(super) struct Outline {
    pub name: Broken,
    pub pieces: Pieces,
    pub lo: Point2,
    pub hi: Point2,
    /// Its ends that meet no other piece.
    pub free: Vec<Point2>,
}

impl Outline {
    pub fn new(name: Broken) -> Outline {
        let (lo, hi) = (name.at, name.at);
        Outline {
            name,
            pieces: Pieces::default(),
            lo,
            hi,
            free: Vec::new(),
        }
    }

    /// The length of the diagonal of its box.
    pub fn size(&self) -> f64 {
        dist(self.lo, self.hi)
    }

    pub fn add(&mut self, piece: &Piece) {
        let (lo, hi) = piece.bounds();
        self.lo = Point2::new(self.lo.x.min(lo.x), self.lo.y.min(lo.y));
        self.hi = Point2::new(self.hi.x.max(hi.x), self.hi.y.max(hi.y));
        let number = self.pieces.all.len();
        self.pieces.all.push(*piece);
        let steps = &mut self.pieces.steps;
        let (center, radius, start, sweep) = match piece.shape {
            Shape::Line => {
                steps.push((number, piece.a, piece.b));
                return;
            }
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
        steps.extend((0..n).map(|k| (number, on(k), on(k + 1))));
    }
}
