//! The sides of one broken outline whose corners are open wide (#9675). Four sides that stop 5 mm
//! before each corner are one window, also when no two free ends stand within 1 mm.
//!
//! Two broken pieces belong together when a free end of the one stands near a free end of the other,
//! seen beside the size of the smaller one. Three kinds of good lines can stand so too, and they are
//! left out:
//!
//! - a bend line: it goes across the part, so its ends stand on the rim of a closed chain, and one of
//!   these chains has the line inside;
//! - the centre line of a closed chain (`marks`), for example at the holes of a bolt circle;
//! - a centre mark that is drawn from its middle.
//!
//! Provenance: our own reading of our own sketch chains (distance from a point to a segment, sweep
//! over sorted ends, disjoint sets: textbook material); no vendor material.

use super::connect::Sets;
use super::curve::dist;
use super::marks::{Ring, along};
use super::outline::{LINK, Outline};
use super::{Budget, ChainError, SketchChains};
use crate::geo2d::Point2;
use std::collections::{BTreeMap, BTreeSet};

/// The widest gap between two pieces of one outline, as a part of the size of the smaller one.
const REACH: f64 = 0.5;

/// The outlines that two or more of `outlines` make together, over gaps that are wider than the
/// link distance.
pub(super) fn far_outlines(
    outlines: &[Outline],
    chains: &SketchChains,
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<Outline>, ChainError> {
    let mut pairs = near_pairs(outlines, work)?;
    if pairs.is_empty() {
        return Ok(Vec::new());
    }
    let rings: Vec<Ring> = chains.closed.iter().map(Ring::of).collect();
    let mut good: BTreeSet<usize> = BTreeSet::new();
    let asked: BTreeSet<usize> = pairs.iter().flat_map(|&(i, j)| [i, j]).collect();
    for i in asked {
        let Some(outline) = outlines.get(i) else {
            continue;
        };
        if outline.pieces.is_star(tol) || goes_across(outline, &rings, work)? {
            good.insert(i);
        }
    }
    pairs.retain(|(i, j)| !good.contains(i) && !good.contains(j));
    if pairs.is_empty() {
        return Ok(Vec::new());
    }
    let centre = centre_lines(outlines, &rings, work)?;
    let mut sets = Sets::new(outlines.len());
    for (i, j) in pairs {
        if !centre.contains(&i) && !centre.contains(&j) {
            sets.union(i, j);
        }
    }
    let mut members: BTreeMap<usize, Vec<&Outline>> = BTreeMap::new();
    for (i, outline) in outlines.iter().enumerate() {
        members.entry(sets.find(i)).or_default().push(outline);
    }
    let joined = members.into_values().filter(|parts| parts.len() > 1);
    Ok(joined.filter_map(|parts| join(&parts)).collect())
}

/// One outline of all `parts`, with the name of the first one.
fn join(parts: &[&Outline]) -> Option<Outline> {
    let mut out = Outline::new(parts.first()?.name.clone());
    for part in parts {
        part.pieces.all.iter().for_each(|piece| out.add(piece));
        out.free.extend(&part.free);
    }
    Some(out)
}

/// Each two outlines that have free ends within reach of each other.
fn near_pairs(
    outlines: &[Outline],
    work: &mut Budget,
) -> Result<BTreeSet<(usize, usize)>, ChainError> {
    let mut ends: Vec<(usize, Point2, f64)> = Vec::new();
    for (i, outline) in outlines.iter().enumerate() {
        let reach = REACH * outline.size();
        ends.extend(outline.free.iter().map(|&at| (i, at, reach)));
    }
    ends.sort_by(|p, q| p.1.x.total_cmp(&q.1.x));
    let mut out = BTreeSet::new();
    for (k, &(i, p, reach)) in ends.iter().enumerate() {
        for &(j, q, other) in ends.iter().skip(k + 1) {
            work.spend(1)?;
            if q.x - p.x > reach {
                break;
            }
            if i != j && dist(p, q) <= reach.min(other) {
                out.insert((i.min(j), i.max(j)));
            }
        }
    }
    Ok(out)
}

/// Whether `outline` is a line across a part, as a bend line is: its two free ends stand on closed
/// chains, and one of these chains has the middle between them inside.
fn goes_across(outline: &Outline, rings: &[Ring], work: &mut Budget) -> Result<bool, ChainError> {
    let &[a, b] = outline.free.as_slice() else {
        return Ok(false);
    };
    let middle = along(a, b, 0.5);
    let (mut on_a, mut on_b, mut inside) = (false, false, false);
    work.spend(rings.len())?;
    for ring in rings {
        let near = |p: Point2| {
            p.x >= ring.lo.x - LINK
                && p.x <= ring.hi.x + LINK
                && p.y >= ring.lo.y - LINK
                && p.y <= ring.hi.y + LINK
        };
        if !near(a) && !near(b) {
            continue;
        }
        work.spend(3 * ring.pts.len())?;
        let (at_a, at_b) = (ring.is_near(a, LINK), ring.is_near(b, LINK));
        on_a |= at_a;
        on_b |= at_b;
        inside |= (at_a || at_b) && ring.contains(middle);
    }
    Ok(on_a && on_b && inside)
}

/// The outlines that are one straight centre line of a closed chain.
fn centre_lines(
    outlines: &[Outline],
    rings: &[Ring],
    work: &mut Budget,
) -> Result<BTreeSet<usize>, ChainError> {
    // The marks are read over all lines, because the two lines of one mark cross each other.
    let mut all: Option<Outline> = None;
    let mut of = Vec::new();
    for (i, outline) in outlines.iter().enumerate() {
        let all = all.get_or_insert_with(|| Outline::new(outline.name.clone()));
        for piece in &outline.pieces.all {
            all.add(piece);
            of.push((i, outline.pieces.all.len() == 1));
        }
    }
    let mut out = BTreeSet::new();
    let Some(all) = all else {
        return Ok(out);
    };
    let mut marks = vec![false; of.len()];
    for ring in rings {
        all.pieces.add_centre_lines_of(ring, &mut marks, work)?;
    }
    for (&(i, alone), mark) in of.iter().zip(marks) {
        if alone && mark {
            out.insert(i);
        }
    }
    Ok(out)
}
