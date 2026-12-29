//! Which closed chains can lie inside an outline that the open pieces of one region make (#9675,
//! #9642). A region is all that is inside one closed chain and in no chain in it, or all that is
//! outside of the closed chains. An outline does not cross a closed chain, so it stays in one
//! region, and only the chains that stand directly in the region can be inside it.
//!
//! The pieces here have no proof that they are marks (`marks`), so each one can be a side. The size of
//! a gap between them decides nothing. A chain can be inside when one of these is true:
//!
//! - More than half of its rim is in the convex hull of all pieces of the region.
//! - It is fully inside one run of linked pieces, or inside all pieces together, read at their size
//!   before a piece was lost (`lost`).
//! - It stands beside a side of a run that is open wide, at any distance: straight out from the side.
//!   That side can be all that is left there of an outline.
//! - It is fully between the two lines on which a single arc of a half turn or less goes on.
//!
//! Pieces that are all on one straight line make no outline: a line has no inside. One loose line in
//! a good part thus takes no Auto side away. An outline of which only one straight side is left looks
//! the same, and is not found.
//!
//! One corner of two lines, with no other piece in the region, has its inside in its angle. A chain
//! that the line of one of the two goes through, past its ends, is not straight out from the corner.
//! An outline with an inner corner of which only these two sides are left looks the same.
//!
//! Two proofs hold for one chain only. A line along the rim of a chain is no side of an outline round
//! it, because no material is between the two. A dimension stands on the chain: two parallel lines
//! of the run are in line with the two outer sides of the chain.
//!
//! Provenance: our own reading of our own sketch chains (convex hull, projection on a line, half
//! planes: textbook material); no vendor material.

use super::connect::Sets;
use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::lost::{Whole, hull, whole, with_openings};
use super::outline::LINK;
use super::ring::{Ring, off, scaled};
use super::stroke::{Stroke, steps};
use super::{Budget, ChainError};
use crate::geo2d::Point2;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// The largest turn of an arc that is read as a half turn. The margin is for the rounding of a
/// drawing.
const HALF_TURN: f64 = PI + 0.02;
/// The largest sine between two parallel lines.
const PARALLEL: f64 = 1e-3;

/// The open pieces of one region that can be sides.
pub(super) struct Region {
    sides: Vec<Side>,
    runs: Vec<Run>,
    /// The ends that stand near no other side, each with the number of its side.
    free: Vec<(usize, Point2)>,
    all: All,
}

/// All sides of a region together: the convex hull, and the same with what its openings can hold.
struct All {
    /// Whether they are all on one straight line, so that no chain can be inside.
    is_line: bool,
    hull: Option<Vec<Point2>>,
    open: Option<Vec<Point2>>,
}

impl All {
    fn of(
        sides: &[&Side],
        free: &[Point2],
        tol: f64,
        work: &mut Budget,
    ) -> Result<All, ChainError> {
        let steps: Vec<_> = sides.iter().flat_map(|side| &side.steps).copied().collect();
        work.spend(steps.len())?;
        let pts = points(sides);
        Ok(All {
            is_line: is_line(&pts, tol),
            hull: hull(&pts)?,
            open: with_openings(&steps, free, tol, work)?,
        })
    }
}

struct Side {
    stroke: Stroke,
    steps: Vec<(Point2, Point2)>,
}

/// Sides whose ends meet or stand near each other.
struct Run {
    /// The numbers of its sides in the region.
    of: Vec<usize>,
    whole: Whole,
}

impl Region {
    pub fn of(strokes: &[Stroke], tol: f64, work: &mut Budget) -> Result<Region, ChainError> {
        let sides: Vec<Side> = strokes
            .iter()
            .map(|&stroke| Side {
                stroke,
                steps: steps(&stroke.piece),
            })
            .collect();
        let (mut sets, free) = linked(&sides, work)?;
        let mut ends_of: BTreeMap<usize, Vec<Point2>> = BTreeMap::new();
        for &(i, at) in &free {
            ends_of.entry(sets.find(i)).or_default().push(at);
        }
        let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..sides.len() {
            members.entry(sets.find(i)).or_default().push(i);
        }
        let mut runs = Vec::new();
        for (root, of) in members {
            let own: Vec<&Side> = of.iter().filter_map(|&i| sides.get(i)).collect();
            let pieces: Vec<Piece> = own.iter().map(|side| side.stroke.piece).collect();
            let pts = points(&own);
            work.spend(pts.len())?;
            let ends = ends_of.remove(&root).unwrap_or_default();
            let whole = whole(&pieces, pts, &ends, tol, work)?;
            runs.push(Run { of, whole });
        }
        let ends: Vec<Point2> = free.iter().map(|&(_, at)| at).collect();
        let all = All::of(&sides.iter().collect::<Vec<_>>(), &ends, tol, work)?;
        Ok(Region {
            sides,
            runs,
            free,
            all,
        })
    }

    /// The broken outlines that the sides come from.
    pub fn outlines(&self) -> impl Iterator<Item = usize> + '_ {
        self.sides.iter().map(|side| side.stroke.of)
    }

    /// The broken outline that can stand round `ring`: `Some(None)` is all of them together.
    pub fn round(
        &self,
        ring: &Ring,
        tol: f64,
        work: &mut Budget,
    ) -> Result<Option<Option<usize>>, ChainError> {
        work.spend(self.sides.len().saturating_add(ring.pts.len()))?;
        let mut no_side = vec![false; self.sides.len()];
        for (side, no_side) in self.sides.iter().zip(&mut no_side) {
            if ring.meets(side.stroke.piece.bounds(), tol) {
                work.spend(side.steps.len().saturating_mul(2 * ring.pts.len()))?;
                *no_side = ring.has_along(&side.stroke.piece, &side.steps, tol);
            }
        }
        for run in &self.runs {
            if self.is_dimension_of(run, ring, tol, work)? {
                for &i in &run.of {
                    if let Some(slot) = no_side.get_mut(i) {
                        *slot = true;
                    }
                }
            }
        }
        let own;
        let all = if no_side.contains(&true) {
            let is_left = |i: usize| no_side.get(i) == Some(&false);
            let left = self.sides.iter().zip(&no_side).filter(|(_, no)| !**no);
            let left: Vec<&Side> = left.map(|(side, _)| side).collect();
            let free = self.free.iter().filter(|(i, _)| is_left(*i));
            let free: Vec<Point2> = free.map(|&(_, at)| at).collect();
            own = All::of(&left, &free, tol, work)?;
            &own
        } else {
            &self.all
        };
        if all.is_line {
            return Ok(None);
        }
        if let Some(hull) = &all.hull {
            work.spend(hull.len().saturating_mul(ring.pts.len()))?;
            if ring.is_mostly_in(hull, tol) {
                return Ok(Some(None));
            }
        }
        if let Some(open) = &all.open {
            work.spend(open.len().saturating_mul(ring.pts.len()))?;
            if ring.is_all_in(open, tol) {
                return Ok(Some(None));
            }
        }
        let is_across = self.is_across_corner(ring, tol, work)?;
        for run in &self.runs {
            let left = |i: &&usize| no_side.get(**i) == Some(&false);
            let Some(first) = run.of.iter().find(left).and_then(|&i| self.sides.get(i)) else {
                continue;
            };
            if let Some(hull) = &run.whole.hull {
                work.spend(hull.len().saturating_mul(ring.pts.len()))?;
                if ring.is_all_in(hull, tol) {
                    return Ok(Some(Some(first.stroke.of)));
                }
            }
            if !run.whole.is_open_wide || is_across {
                continue;
            }
            for side in run
                .of
                .iter()
                .filter(left)
                .filter_map(|&i| self.sides.get(i))
            {
                work.spend(ring.pts.len())?;
                let piece = &side.stroke.piece;
                if stands_beside(piece, ring, tol)
                    || (run.of.len() == 1 && opens_to(piece, ring, tol))
                {
                    return Ok(Some(Some(side.stroke.of)));
                }
            }
        }
        Ok(None)
    }

    /// Whether one corner of two lines is all that the region has, and the line of one of them, past
    /// its ends, goes through `ring`. An outline without an inner corner stands on one side of each
    /// of its lines, so `ring` is not inside.
    fn is_across_corner(
        &self,
        ring: &Ring,
        tol: f64,
        work: &mut Budget,
    ) -> Result<bool, ChainError> {
        let [p, q] = self.sides.as_slice() else {
            return Ok(false);
        };
        let lines = [&p.stroke.piece, &q.stroke.piece];
        let is_corner = self.runs.len() == 1 && self.free.len() == 2;
        if !is_corner || lines.iter().any(|piece| piece.shape != Shape::Line) {
            return Ok(false);
        }
        work.spend(4 * ring.pts.len())?;
        let goes_through = |piece: &&Piece| {
            let u = scaled(sub(piece.b, piece.a), 1.0 / dist(piece.a, piece.b));
            let (lo, hi) = ring.extent(piece.a, Point2::new(-u.y, u.x));
            lo < -tol && hi > tol
        };
        let is_on = |piece: &&Piece| !ring.cuts(piece.a, piece.b).is_empty();
        Ok(lines.iter().any(goes_through) && !lines.iter().any(is_on))
    }

    /// Whether `run` is a dimension that stands on `ring`: two parallel lines of it are in line with
    /// the two outer sides of the ring. An outline that goes round the ring has more room there.
    fn is_dimension_of(
        &self,
        run: &Run,
        ring: &Ring,
        tol: f64,
        work: &mut Budget,
    ) -> Result<bool, ChainError> {
        let sides = run.of.iter().filter_map(|&i| self.sides.get(i));
        let lines: Vec<&Piece> = sides
            .map(|side| &side.stroke.piece)
            .filter(|piece| piece.shape == Shape::Line)
            .collect();
        for (k, p) in lines.iter().enumerate() {
            work.spend(ring.pts.len() + lines.len())?;
            let length = dist(p.a, p.b);
            if length <= tol {
                continue;
            }
            let u = scaled(sub(p.b, p.a), 1.0 / length);
            // The line stands on one outer side when all of the ring is on one side of it.
            let across = Point2::new(-u.y, u.x);
            let (lo, hi) = ring.extent(p.a, across);
            let far = if lo.abs() <= tol {
                hi
            } else if hi.abs() <= tol {
                lo
            } else {
                continue;
            };
            let on_far = |q: &&&Piece| {
                let v = sub(q.b, q.a);
                let off = |r: Point2| (dot(sub(r, p.a), across) - far).abs() <= tol;
                off(q.a) && off(q.b) && cross(u, v).abs() <= PARALLEL * dist(q.a, q.b)
            };
            // The two lines stand past the same end of the ring, and not beside it.
            let (from, to) = ring.extent(p.a, u);
            let past = |q: &Piece| {
                let (s, t) = (dot(sub(q.a, p.a), u), dot(sub(q.b, p.a), u));
                if s.min(t) >= to - LINK {
                    1
                } else if s.max(t) <= from + LINK {
                    -1
                } else {
                    0
                }
            };
            let end = past(p);
            if end != 0
                && lines
                    .iter()
                    .skip(k + 1)
                    .filter(on_far)
                    .any(|q| past(q) == end)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The sides in sets that are linked: an end stands near an end of the other side, or near the side
/// itself, as a dimension line stands on its extension line. Then the ends that stand near no other
/// side, each with the number of its side.
fn linked(sides: &[Side], work: &mut Budget) -> Result<(Sets, Vec<(usize, Point2)>), ChainError> {
    let mut sets = Sets::new(sides.len());
    // Each end, with its side and whether it stands near another one.
    let mut ends: Vec<(usize, Point2, bool)> = Vec::new();
    for (i, side) in sides.iter().enumerate() {
        let piece = &side.stroke.piece;
        ends.extend([(i, piece.a, false), (i, piece.b, false)]);
    }
    ends.sort_by(|p, q| p.1.x.total_cmp(&q.1.x));
    for (i, side) in sides.iter().enumerate() {
        for &(a, b) in &side.steps {
            let first = ends.partition_point(|end| end.1.x < a.x.min(b.x) - LINK);
            for (j, at, near) in ends.iter_mut().skip(first) {
                work.spend(1)?;
                if at.x > a.x.max(b.x) + LINK {
                    break;
                }
                if i != *j && off(*at, a, b) <= LINK {
                    sets.union(i, *j);
                    *near = true;
                }
            }
        }
    }
    let free = ends.into_iter().filter(|end| !end.2);
    Ok((sets, free.map(|(i, at, _)| (i, at)).collect()))
}

/// Whether all `pts` stand on one straight line, within two times `tol`.
fn is_line(pts: &[Point2], tol: f64) -> bool {
    let farthest = |from: Point2| {
        let far = |p: &&Point2, q: &&Point2| dist(**p, from).total_cmp(&dist(**q, from));
        pts.iter().max_by(far).copied()
    };
    // The farthest point from any point is an end of the line, and the farthest one from there is the
    // other end.
    let Some(a) = pts.first().and_then(|&first| farthest(first)) else {
        return true;
    };
    let b = farthest(a).unwrap_or(a);
    pts.iter().all(|&p| off(p, a, b) <= 2.0 * tol)
}

/// All ends of the steps of `sides`.
fn points(sides: &[&Side]) -> Vec<Point2> {
    let steps = sides.iter().flat_map(|side| &side.steps);
    steps.flat_map(|&(a, b)| [a, b]).collect()
}

/// Whether a part of `ring` stands straight out from the side `piece`, at any distance. An arc of less
/// than a half turn is read as its chord. A larger one shows its circle.
fn stands_beside(piece: &Piece, ring: &Ring, tol: f64) -> bool {
    let length = dist(piece.a, piece.b);
    let is_flat = match piece.shape {
        Shape::Line => true,
        Shape::Arc { sweep, .. } => sweep.abs() < 2.0 * PI - HALF_TURN,
        Shape::Circle { .. } => false,
    };
    if !is_flat || length <= tol {
        return false;
    }
    let (from, to) = ring.extent(piece.a, scaled(sub(piece.b, piece.a), 1.0 / length));
    to.min(length) - from.max(0.0) > tol
}

/// Whether all of `ring` stands between the two lines on which the arc `piece` goes on.
fn opens_to(piece: &Piece, ring: &Ring, tol: f64) -> bool {
    let Shape::Arc {
        center,
        radius,
        sweep,
        ..
    } = piece.shape
    else {
        return false;
    };
    // A point is on the inner side of the tangent at `end` when it is nearer to the centre than the
    // tangent is, seen along the radius.
    let deep = |end: Point2| {
        let (_, far) = ring.extent(center, scaled(sub(end, center), 1.0 / radius));
        far < radius - tol
    };
    sweep.abs() <= HALF_TURN && deep(piece.a) && deep(piece.b)
}
