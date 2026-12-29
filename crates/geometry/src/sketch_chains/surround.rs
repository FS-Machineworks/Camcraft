//! Which closed chains stand inside a broken outline (#9580). The nesting is read over the closed
//! chains only, so an outline that is open or lost does not count: a hole inside it reads as an
//! outer boundary. This module says for which chains that can be so.
//!
//! The rule is: refuse when not sure (#9675, #9642).
//!
//! 1. Pieces that go straight on over a common end are one stroke (`stroke`).
//! 2. A stroke is harmless only with a proof that it is a mark (`marks`). A stroke that can be a side
//!    together with other strokes gets no proof (`gate`).
//! 3. Each other stroke can be a side of a broken outline. An outline does not cross a closed chain,
//!    so a stroke counts in each region that it passes: directly inside of one closed chain, or
//!    outside of all.
//! 4. A closed chain that can lie inside an outline of the strokes of its region is unsure (`reach`).
//! 5. A chain in an unsure chain is unsure, because its nesting counts the same loops. A chain in one
//!    that a side ends in is unsure too, because the outline can go on in there.
//! 6. A chain is sure only when the first reading of the open pieces (`cover`) says so too. The proofs
//!    repair a wrong side, and no chain that was refused before them gets a side from them.
//!
//! Provenance: our own reading of our own sketch chains (plane geometry: textbook material); no
//! vendor material.

use super::cover::covered;
use super::curve::dist;
use super::gate::Regions;
use super::marks::marks;
use super::outline::{Outline, outlines};
use super::reach::Region;
use super::ring::{Ring, along};
use super::stroke::{Stroke, steps, strokes};
use super::{Budget, ChainError, ChainId, SketchChains, WORK_LIMIT};
use crate::drawing::LayeredEntity as LayeredPrimitive;
use crate::geo2d::Point2;
use std::collections::{BTreeMap, BTreeSet};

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
    let mut work = Budget(WORK_LIMIT);
    let strokes = strokes(&outlines, tol, &mut work)?;
    let rings: Vec<Ring> = chains.closed.iter().map(Ring::of).collect();
    let of = strokes
        .iter()
        .map(|stroke| regions(stroke, &rings, tol, &mut work));
    let of = of.collect::<Result<Vec<_>, _>>()?;
    // The regions with a stroke: `None` is the region outside of all closed chains.
    let used: BTreeSet<Option<usize>> = of.iter().flatten().copied().collect();
    let number: BTreeMap<ChainId, usize> = (chains.closed.iter().map(|c| c.id)).zip(0..).collect();
    let mut in_region: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    for (i, chain) in chains.closed.iter().enumerate() {
        let Ok(nesting) = &chain.nesting else {
            // It crosses another chain, so it can stand in each region.
            for &region in used.iter().filter(|region| **region != Some(i)) {
                in_region.entry(region).or_default().push(i);
            }
            continue;
        };
        let parent = nesting.parent.and_then(|id| number.get(&id).copied());
        in_region.entry(parent).or_default().push(i);
    }
    let regions = Regions {
        of,
        rings: in_region,
    };
    let marks = marks(&strokes, &rings, &regions, tol, &mut work)?;
    let mut of_region: BTreeMap<Option<usize>, Vec<Stroke>> = BTreeMap::new();
    for ((stroke, of), _) in strokes
        .iter()
        .zip(&regions.of)
        .zip(&marks)
        .filter(|(_, mark)| !**mark)
    {
        for &region in of {
            of_region.entry(region).or_default().push(*stroke);
        }
    }
    // The chains that a side ends in, so that only what stands in them is unsure.
    let mut entered = BTreeMap::new();
    for (region, strokes) in of_region {
        let Some(inside) = regions.rings.get(&region) else {
            continue;
        };
        let region = Region::of(&strokes, tol, &mut work)?;
        let widest = widest(&region, &outlines);
        for &i in inside {
            let (Some(chain), Some(ring)) = (chains.closed.get(i), rings.get(i)) else {
                continue;
            };
            let Some(one) = region.round(ring, tol, &mut work)? else {
                if let Some(outline) = region
                    .ends_in(ring, tol, &mut work)?
                    .and_then(|of| outlines.get(of))
                {
                    entered.insert(chain.id, outline.name.clone());
                }
                continue;
            };
            // The widest outline gives the name when all of them together stand round a chain.
            if let Some(outline) = one.or(widest).and_then(|of| outlines.get(of)) {
                out.insert(chain.id, outline.name.clone());
            }
        }
    }
    // The second condition: the first reading, for each chain that is sure until here.
    let all = outlines
        .iter()
        .reduce(|p, q| if q.size() > p.size() { q } else { p });
    let mut more = Vec::new();
    covered(
        chains,
        &outlines,
        tol,
        |id| out.contains_key(&id),
        |id, one| {
            let outline = one.map_or(all, |i| outlines.get(i));
            more.extend(outline.map(|outline| (id, outline.name.clone())));
        },
    )?;
    out.extend(more);
    take_all_inside(chains, &number, &entered, &mut out, &mut work)?;
    Ok(out)
}

/// The number of the widest outline of the region; the first one when two are equal.
fn widest(region: &Region, outlines: &[Outline]) -> Option<usize> {
    let size = |of: usize| outlines.get(of).map_or(0.0, Outline::size);
    region
        .outlines()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .reduce(|p, q| if size(q) > size(p) { q } else { p })
}

/// Adds each chain that stands in an unsure one, or in one that a side of a broken outline ends in.
fn take_all_inside(
    chains: &SketchChains,
    number: &BTreeMap<ChainId, usize>,
    entered: &BTreeMap<ChainId, Broken>,
    out: &mut BTreeMap<ChainId, Broken>,
    work: &mut Budget,
) -> Result<(), ChainError> {
    let parent = |i: usize| {
        let nesting = chains.closed.get(i)?.nesting.as_ref().ok()?;
        number.get(&nesting.parent?).copied()
    };
    let mut more = Vec::new();
    for (i, chain) in chains.closed.iter().enumerate() {
        let depth = chain.nesting.as_ref().map_or(0, |nesting| nesting.depth);
        let mut at = parent(i);
        // Each step goes one loop out, so there are at most `depth` steps.
        for _ in 0..depth {
            work.spend(1)?;
            let Some(round) = at.and_then(|j| chains.closed.get(j)) else {
                break;
            };
            if let Some(broken) = out.get(&round.id).or(entered.get(&round.id)) {
                more.push((chain.id, broken.clone()));
                break;
            }
            at = at.and_then(parent);
        }
    }
    for (id, broken) in more {
        out.entry(id).or_insert(broken);
    }
    Ok(())
}

/// The regions that `stroke` passes, each as the innermost closed chain round it. A part that runs
/// on the rim of a chain counts outside of the chain: inside, it is a side of the chain itself.
fn regions(
    stroke: &Stroke,
    rings: &[Ring],
    tol: f64,
    work: &mut Budget,
) -> Result<BTreeSet<Option<usize>>, ChainError> {
    let bounds = stroke.piece.bounds();
    work.spend(rings.len())?;
    let near: Vec<(usize, &Ring)> = (rings.iter().enumerate())
        .filter(|(_, ring)| ring.meets(bounds, tol))
        .collect();
    let corners: usize = near.iter().map(|(_, ring)| ring.pts.len()).sum();
    let mut out = BTreeSet::new();
    for (a, b) in steps(&stroke.piece) {
        work.spend(corners)?;
        let mut parts: Vec<f64> = near.iter().flat_map(|(_, ring)| ring.cuts(a, b)).collect();
        parts.extend([0.0, 1.0]);
        parts.sort_by(f64::total_cmp);
        for w in parts.windows(2) {
            let &[from, to] = w else { continue };
            // A rest of the length of the tolerance is a rounding at the rim.
            if (to - from) * dist(a, b) <= tol {
                continue;
            }
            work.spend(corners.saturating_mul(2))?;
            let middle = along(a, b, 0.5 * (from + to));
            let round = near
                .iter()
                .filter(|(_, ring)| ring.contains(middle) && !ring.is_near(middle, tol));
            let innermost = round.min_by(|(_, p), (_, q)| p.size().total_cmp(&q.size()));
            out.insert(innermost.map(|&(i, _)| i));
        }
    }
    Ok(out)
}
