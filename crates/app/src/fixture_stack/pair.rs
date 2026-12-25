//! What one fixture is to one other one, face by face (#8329).
//!
//! Provenance: our own reading of two meshes; see [`super`] for the laws.

use super::plan::{Face, over};
use super::{CONTACT_TOL, Steel};

/// Two faces are a seat when the distance between them changes by no more
/// than this, mm for each mm (0.6 degrees). A contact within [`CONTACT_TOL`]
/// is then a strip of 2 mm or more, however the faces are cut into triangles;
/// a steeper one is a line.
const SEAT_LEAN: f64 = 0.01;
/// A face steeper than this, mm for each mm, is a side wall: nothing stands
/// on it. 45 degrees is a seat still (an inclined block on its wedge).
const WALL: f64 = 1.01;
/// Two faces are parallel under this change of their distance, mm for each
/// mm: 0.001 mm over 100 mm, the dust of a file.
const PARALLEL: f64 = 1e-5;

/// A distance under a fixture. The variants are in the order of trust.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub(super) enum Dist {
    /// Between faces that a fixture can stand on.
    Open(f64),
    /// To or from a side wall only.
    Wall(f64),
}

impl Dist {
    pub(super) fn mm(self) -> f64 {
        match self {
            Self::Open(g) | Self::Wall(g) => g,
        }
    }
}

/// The faces of one fixture that point down, read against the faces of
/// another one that point up.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pair {
    /// It rests on the other one with a flat share.
    pub(super) seat: bool,
    /// It touches on a line or on a wall, or it reaches in: no seat, no gap.
    pub(super) into: bool,
    /// The smallest distance, when it does not rest.
    pub(super) gap: Option<Dist>,
    /// The plan area where it stands over the other one, mm^2.
    pub(super) area: f64,
}

fn least(old: Option<f64>, gap: f64) -> Option<f64> {
    Some(old.map_or(gap, |n| n.min(gap)))
}

/// Can a face of `up` that points down lie over a face of `low` that points
/// up? Read from the boxes: it costs no face pair.
pub(super) fn can_stand(up: &Steel, low: &Steel) -> bool {
    let top = up.down.iter().flat_map(|t| [t.a.z, t.b.z, t.c.z]).fold(up.solid.min.z, f64::max);
    over(&up.solid, &low.solid) && low.solid.min.z < top + CONTACT_TOL
}

/// Reads `up` over `low`; `None` when the budget is spent. With `whole` the
/// area is complete; without it the reading ends at the first seat.
pub(super) fn read(up: &Steel, low: &Steel, whole: bool, pairs: &mut usize) -> Option<Pair> {
    let mut out = Pair::default();
    if !can_stand(up, low) {
        return Some(out);
    }
    let down: Vec<Face> = up.down.iter().map(Face::new).collect();
    let (mut seat, mut steep, mut wall) = (None, None, None);
    let (mut line, mut pierced) = (false, false);
    let (mut flat, mut leaning, mut tipped) = (false, false, false);
    for t in &low.up {
        *pairs = pairs.checked_sub(down.len())?;
        let top = Face::new(t);
        for d in &down {
            let Some((gap, area)) = d.nearest_over(&top) else { continue };
            // Contact is read square to the faces, not along Z.
            let near = gap * d.square(&top);
            let walls = d.steep().max(top.steep()) > WALL;
            let lean = d.lean(&top);
            let seats = !walls && lean <= SEAT_LEAN;
            if near < -CONTACT_TOL {
                // It goes through the face: no contact, however near the
                // crossing is.
                out.into = true;
                pierced |= !seats && !walls;
                tipped |= seats && lean > PARALLEL;
                continue;
            }
            out.area += area;
            if near <= CONTACT_TOL {
                flat |= seats && lean <= PARALLEL;
                leaning |= seats && lean > PARALLEL;
                out.into |= !seats;
                line |= !seats && !walls;
            } else if walls {
                wall = least(wall, gap);
            } else if seats {
                seat = least(seat, gap);
            } else {
                steep = least(steep, gap);
            }
            if flat && !whole {
                out.seat = true;
                return Some(out);
            }
        }
    }
    // A slope that goes through the plate is near it at the crossing, and how
    // much of that one triangle holds is the mesh's choice: no seat.
    out.seat = flat || (leaning && !tipped);
    out.into |= leaning && tipped;
    // Beside a line contact the steep faces rise from it: that is no gap (a
    // round bar on a plate). Where a slope goes through the plate its next
    // triangle is near by the mesh only, so a seat's distance comes first.
    let steep = steep.filter(|_| !line);
    let open = match (seat, steep) {
        (Some(a), Some(b)) if !pierced => Some(f64::min(a, b)),
        (a, b) => a.or(b),
    };
    if !out.seat {
        out.gap = open.map(Dist::Open).or(wall.filter(|_| !out.into).map(Dist::Wall));
    }
    Some(out)
}
