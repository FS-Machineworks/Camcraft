//! The one question that comes before each proof of a mark (#9675): can the open piece be a side of a
//! broken outline together with other open pieces? In doubt the answer is yes, and the piece gets no
//! proof.
//!
//! Each proof in `marks` and in `reach` takes a [`Loose`], and only this module makes one. So a new
//! proof can not go round the question. The answer is yes in these cases:
//!
//! - A line has a corner: one of its ends stands near an end of another open piece that is not on the
//!   same straight line. A dash of the line, or the other half of a side, is on that line.
//! - Lines go round a closed chain together: the chain is on one side of each of three of them, no two
//!   of the three cross, and the three leave no more than one side open. Two sides of an outline do
//!   not cross, so the bend lines of a sheet that cross each other go round nothing.
//! - A run of linked pieces goes round the chain, so it is itself an outline with a gap.
//! - A line on the rim of a chain has a corner with a line that is not on the rim.
//!
//! Good drawings have marks on all sides of a chain too. These are asked less, and each has its test:
//!
//! - The two lines of one length of a centre mark, and the specks of a text: about their ends only.
//! - Two lines of different lengths that cross at a right angle in the middle of both, as the centre
//!   lines of a part do: they go round a chain only when each two neighbours of the three end nearer
//!   to each other than they are long.
//! - A bend line between two inner corners of the rim, as the fold of a flap is: about its ends only.
//!
//! Provenance: our own reading of our own sketch chains (half planes, sweep over sorted ends: textbook
//! material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, sub};
use super::go_round::{OPEN, Side, facing, go_round};
use super::line::Line;
use super::lost::hull;
use super::outline::LINK;
use super::ring::Ring;
use super::stroke::Stroke;
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::collections::{BTreeMap, BTreeSet};

/// Two ends within this distance (mm) can be a corner of an outline.
pub(super) const NEAR: f64 = 3.0;
/// The same for a centre line, as a part of its length.
const CORNER: f64 = 0.25;

/// Something that can not be a side together with other open pieces.
pub(super) struct Loose<'a, T: ?Sized>(&'a T);

impl<T: ?Sized> std::ops::Deref for Loose<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0
    }
}

/// The strokes of each region, and the closed chains that stand directly in it.
pub(super) struct Regions {
    /// For each stroke: the regions that it passes.
    pub of: Vec<BTreeSet<Option<usize>>>,
    pub rings: BTreeMap<Option<usize>, Vec<usize>>,
}

/// What is known about each line of a drawing.
pub(super) struct Gate {
    /// The distance from an end of the line to the nearest end that can make a corner with it.
    corner: Vec<f64>,
    /// The same, to an end of a piece that is not a parallel line.
    turned: Vec<f64>,
    /// For each stroke: whether it goes round a chain together with others.
    round: Vec<bool>,
}

impl Gate {
    pub fn of(
        strokes: &[Stroke],
        lines: &[Line],
        work: &mut Budget,
        tol: f64,
    ) -> Result<Gate, ChainError> {
        let mut ends: Vec<(Point2, usize)> = Vec::new();
        for (i, stroke) in strokes.iter().enumerate() {
            ends.extend([(stroke.piece.a, i), (stroke.piece.b, i)]);
        }
        ends.sort_by(|p, q| p.0.x.total_cmp(&q.0.x));
        let mut corner = Vec::with_capacity(lines.len());
        let mut turned = Vec::with_capacity(lines.len());
        for line in lines {
            let reach = NEAR.max(CORNER * line.length());
            let (mut nearest, mut nearest_turned) = (f64::INFINITY, f64::INFINITY);
            for own in [line.a, line.b] {
                let first = ends.partition_point(|end| end.0.x < own.x - reach);
                for &(at, i) in ends.iter().skip(first) {
                    work.spend(1)?;
                    if at.x > own.x + reach {
                        break;
                    }
                    let apart = dist(at, own);
                    let Some(piece) = strokes.get(i).map(|stroke| &stroke.piece) else {
                        continue;
                    };
                    if apart < nearest && !is_on(piece, line, tol) {
                        nearest = apart;
                    }
                    if apart < nearest_turned && !is_parallel(piece, line) {
                        nearest_turned = apart;
                    }
                }
            }
            corner.push(nearest);
            turned.push(nearest_turned);
        }
        Ok(Gate {
            corner,
            turned,
            round: vec![false; strokes.len()],
        })
    }

    /// The line number `i`, when its ends are free of corners.
    pub fn with_free_ends<'a>(&self, i: usize, line: &'a Line) -> Option<Loose<'a, Line>> {
        (*self.corner.get(i)? > NEAR).then_some(Loose(line))
    }

    /// The line number `i`, when it is no side. `is_centre_line` asks for the wider corner.
    pub fn loose<'a>(
        &self,
        i: usize,
        line: &'a Line,
        is_centre_line: bool,
    ) -> Option<Loose<'a, Line>> {
        if line.of.iter().any(|&i| self.round.get(i) != Some(&false)) {
            return None;
        }
        let wide = *self.turned.get(i)? > CORNER * line.length();
        self.with_free_ends(i, line)
            .filter(|_| wide || !is_centre_line)
    }

    /// Finds the lines that go round a chain together. `is_mark` are the strokes that already have a
    /// proof: the centre marks and the specks. `is_cross` says for each line if another one crosses it
    /// in the middle of both.
    pub fn read_round(
        &mut self,
        (strokes, lines, rings): (&[Stroke], &[Line], &[Ring]),
        regions: &Regions,
        (is_mark, is_cross): (&[bool], &[bool]),
        tol: f64,
        work: &mut Budget,
    ) -> Result<(), ChainError> {
        let is_side = |i: &usize| is_mark.get(*i) == Some(&false);
        let mut all: Vec<Side> = Vec::new();
        for (line, &is_cross) in lines.iter().zip(is_cross) {
            if !line.is_whole || !line.of.iter().any(is_side) || is_fold(line, rings, work)? {
                continue;
            }
            let piece = Piece::line(line.a, line.b);
            all.push(Side::of(&piece, line.of.clone(), is_cross));
        }
        for (i, stroke) in strokes.iter().enumerate().filter(|(i, _)| is_side(i)) {
            if stroke.piece.shape != Shape::Line {
                all.push(Side::of(&stroke.piece, vec![i], false));
            }
        }
        for (region, inside) in &regions.rings {
            work.spend(all.len())?;
            let is_in = |i: &usize| regions.of.get(*i).is_some_and(|of| of.contains(region));
            let sides: Vec<&Side> = all.iter().filter(|s| s.of.iter().any(is_in)).collect();
            if sides.len() < 2 {
                continue;
            }
            for ring in inside.iter().filter_map(|&i| rings.get(i)) {
                let mut found = facing(&sides, ring, tol, work)?;
                if !go_round(&found, true, work)? {
                    // The centre lines of the parts round a part are no outline of it.
                    found.retain(|facing| !facing.side.is_cross);
                    if !go_round(&found, false, work)? {
                        continue;
                    }
                }
                for &i in found.iter().flat_map(|facing| &facing.side.of) {
                    if let Some(slot) = self.round.get_mut(i) {
                        *slot = true;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The points of a run of linked pieces, when the run does not go round `ring`.
pub(super) fn loose_run<'a>(
    pts: &'a [Point2],
    ring: &Ring,
    tol: f64,
    work: &mut Budget,
) -> Result<Option<Loose<'a, [Point2]>>, ChainError> {
    work.spend(pts.len())?;
    let Some(hull) = hull(pts)? else {
        return Ok(Some(Loose(pts)));
    };
    work.spend(hull.len().saturating_mul(ring.pts.len()))?;
    Ok((!ring.is_mostly_in(&hull, tol)).then_some(Loose(pts)))
}

/// Takes the lines out of `on_rim` that have a corner with a piece that is not on the rim. `pieces` are
/// all open pieces of the region.
pub(super) fn keep_loose_on_rim(
    on_rim: &mut [bool],
    pieces: &[&Piece],
    tol: f64,
    work: &mut Budget,
) -> Result<(), ChainError> {
    let was = on_rim.to_vec();
    for ((slot, piece), _) in on_rim
        .iter_mut()
        .zip(pieces)
        .zip(&was)
        .filter(|(_, was)| **was)
    {
        work.spend(pieces.len())?;
        let has_corner = pieces.iter().zip(&was).any(|(other, was)| {
            let near = |p: Point2| dist(p, piece.a).min(dist(p, piece.b)) <= NEAR;
            !was && (near(other.a) || near(other.b)) && !is_straight_on(other, piece, tol)
        });
        *slot = !has_corner;
    }
    Ok(())
}

/// Whether `piece` is a line on the straight line through `line`.
fn is_on(piece: &Piece, line: &Line, tol: f64) -> bool {
    piece.shape == Shape::Line && line.is_on(piece.a, tol) && line.is_on(piece.b, tol)
}

fn is_parallel(piece: &Piece, line: &Line) -> bool {
    let (u, v) = (sub(piece.b, piece.a), sub(line.b, line.a));
    let long = dist(piece.a, piece.b) * line.length();
    piece.shape == Shape::Line && cross(u, v).abs() <= OPEN * long
}

/// Whether the line goes through one closed chain from an inner corner of its rim to another one.
fn is_fold(line: &Line, rings: &[Ring], work: &mut Budget) -> Result<bool, ChainError> {
    for ring in rings {
        work.spend(1)?;
        if !ring.meets((line.lo, line.hi), LINK) {
            continue;
        }
        work.spend(3 * ring.pts.len())?;
        if ring.has_inner_corner(line.a, LINK)
            && ring.has_inner_corner(line.b, LINK)
            && ring.contains(line.middle())
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_straight_on(piece: &Piece, line: &Piece, tol: f64) -> bool {
    let u = sub(line.b, line.a);
    let on = |p: Point2| cross(u, sub(p, line.a)).abs() <= tol * dist(line.a, line.b);
    piece.shape == Shape::Line && line.shape == Shape::Line && on(piece.a) && on(piece.b)
}
