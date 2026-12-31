//! The walls that a tap's thread does not own (#10189): on the axis of a tapped hole, the facets that stand nearer than the wall of that hole - a smaller lower (or upper) bore of a stepped hole. Our own geometry (plan distance and chord sagitta about the axis) on the common tapping practice that a tap cuts its thread into the one hole drilled for it; no vendor source.
//!
//! A tap is judged at its thread's core, because the ring from the core to
//! the major diameter is the thread that it cuts. That reading is right on
//! the wall of the tapped hole only. In a smaller hole on the same axis the
//! same ring is part metal, also where the core fits the smaller hole.
//!
//! The wall of the hole is read from the MODEL: a wall that stands on the
//! declared radius, else the widest wall between the entry and the floor of
//! the hole that the thread can meet. So a hole declared at its thread's
//! nominal size, on a model that draws it at tap-drill size, keeps its own
//! wall, and a smaller hole below it in the same span does not become one. A
//! round wall names the hole before a facet of a cross bore or of a cone does.

use super::hole_wall::{WALL_SAG, facet_sag, nearest};
use crate::geometry::Triangle;

/// How much nearer than the hole's own wall a facet may stand and still be
/// that wall, mm: the gouge tolerance's size, far over the rounding of an
/// STL vertex.
const WALL_TOL: f64 = 0.01;

/// How far a facet's normal may lean out of the plane square to the axis
/// and still be a wall (sine of the lean).
const WALL_NZ: f64 = 0.1;

/// One tapped hole, in the frame of the facets with its axis along Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TappedHole {
    pub xy: [f64; 2],
    /// Declared radius, mm.
    pub radius: f64,
    /// Major radius of the tap, mm: a wider wall is not threaded.
    pub thread_radius: f64,
    pub entry_z: f64,
    pub floor_z: f64,
    /// The lowest Z that the tap reaches in the hole, mm.
    pub bottom_z: f64,
}

/// Where a wall stands about an axis: its nearest vertex and its nearest
/// point, mm.
#[derive(Clone, Copy)]
struct Stand {
    vertex: f64,
    point: f64,
}

fn corners(f: &Triangle) -> [[f64; 3]; 3] {
    [[f.a.x, f.a.y, f.a.z], [f.b.x, f.b.y, f.b.z], [f.c.x, f.c.y, f.c.z]]
}

fn stand(t: &[[f64; 3]; 3], c: [f64; 2]) -> Stand {
    let vertex = t.iter().map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).fold(f64::INFINITY, f64::min);
    Stand { vertex, point: nearest(t, c) }
}

fn is_wall(f: &Triangle) -> bool {
    let n = (f.b - f.a).cross(f.c - f.a);
    let len = n.dot(n).sqrt();
    len > 1e-12 && n.z.abs() <= WALL_NZ * len
}

/// A wall facet, read about the axis of a hole.
struct Wall {
    /// The nearest and the farthest corner.
    r: [f64; 2],
    /// The lowest and the highest corner.
    z: [f64; 2],
    corners: [f64; 3],
    /// How far the facet leans in or out over its own height.
    lean: f64,
    stand: Stand,
}

impl Wall {
    fn of(f: &Triangle, c: [f64; 2]) -> Self {
        let t = corners(f);
        let r = t.map(|p| (p[0] - c[0]).hypot(p[1] - c[1]));
        let span = |v: [f64; 3]| [v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2])];
        let z = span(t.map(|p| p[2]));
        let n = (f.b - f.a).cross(f.c - f.a);
        let lean = (z[1] - z[0]) * n.z.abs() / n.x.hypot(n.y).max(1e-12);
        Self { r: span(r), z, corners: r, lean, stand: stand(&t, c) }
    }

    /// Each corner stands at one radius.
    fn is_round(&self) -> bool {
        self.r[1] - self.r[0] <= WALL_TOL
    }

    fn on(&self, r: f64) -> bool {
        self.corners.iter().any(|c| (c - r).abs() <= WALL_TOL)
    }

    /// The facet is of the cylinder `r`. A corner can stand on a chord of it,
    /// where a cross bore cuts a side. A cone leans, and is not of it.
    fn is_part_of_a_cylinder(&self, r: f64) -> bool {
        self.lean <= WALL_TOL && self.corners.iter().all(|c| (c - r).abs() <= WALL_SAG)
    }
}

impl TappedHole {
    fn readable(&self) -> bool {
        let read = [self.xy[0], self.xy[1], self.radius, self.thread_radius, self.entry_z, self.floor_z, self.bottom_z];
        read.iter().all(|v| v.is_finite()) && self.radius > 0.0
    }

    /// The hole's own wall on the model (module doc); the declared radius
    /// where the model draws no wall that the thread can meet in the hole's
    /// span.
    fn own_wall<'a>(&self, facets: impl Iterator<Item = &'a Triangle>) -> Stand {
        // A wall under the end of the tap is not cut: it names nothing.
        let end = self.floor_z.max(self.bottom_z);
        let walls: Vec<Wall> = facets
            .filter(|f| is_wall(f))
            .map(|f| Wall::of(f, self.xy))
            .filter(|w| w.z[1] > end + WALL_TOL && w.z[0] < self.entry_z - WALL_TOL)
            .collect();
        // The widest wall that the thread can meet, never the narrowest: of
        // two holes the narrow one is the metal that must hold the post.
        let reach = self.radius.max(self.thread_radius) + WALL_TOL;
        let own = |round: bool| {
            let read = || walls.iter().filter(move |w| !round || w.is_round());
            if read().any(|w| w.on(self.radius)) {
                return Some(self.radius);
            }
            read().map(|w| w.r[0]).filter(|&r| r <= reach).reduce(f64::max)
        };
        let least = |r: f64, whole: bool| {
            walls
                .iter()
                .filter(|w| w.on(r) && (!whole || w.is_part_of_a_cylinder(r)))
                .map(|w| w.stand)
                .reduce(|o, s| Stand { vertex: o.vertex.min(s.vertex), point: o.point.min(s.point) })
        };
        // A round wall goes first. A facet of a cross bore, or of a steep cone
        // between two holes, has corners at different radii: it names the hole
        // only where the model has no round wall in it.
        own(true)
            .and_then(|r| least(r, true))
            .or_else(|| own(false).and_then(|r| least(r, false)))
            .unwrap_or(Stand { vertex: self.radius, point: self.radius })
    }

    /// Whether `t` stands inside the wall `own`. The vertices decide for a
    /// round wall, whatever the count of its sides; a flat (a sagitta over
    /// [`WALL_SAG`]) is read at its nearest point.
    fn inside(&self, t: &[[f64; 3]; 3], own: Stand) -> bool {
        let s = stand(t, self.xy);
        s.vertex < own.vertex - WALL_TOL
            || (s.point < own.point - WALL_TOL && facet_sag(t, self.xy).is_none_or(|sag| sag > WALL_SAG))
    }
}

/// The facets of `judged` that stand inside the wall of one of the tapped
/// `holes`: metal that the thread of that hole does not own. The wall is
/// read on `model`, all the bodies that can draw it. A facet or a hole that
/// is not finite owns nothing here: the solid law refuses it by name.
#[must_use]
pub fn inside_the_tapped_wall(holes: &[TappedHole], model: &[&[Triangle]], judged: &[Triangle]) -> Vec<Triangle> {
    let owns: Vec<(&TappedHole, Stand)> = holes
        .iter()
        .filter(|h| h.readable())
        .map(|h| (h, h.own_wall(model.iter().flat_map(|m| m.iter()))))
        .collect();
    judged
        .iter()
        .filter(|f| {
            let t = corners(f);
            t.iter().flatten().all(|v| v.is_finite()) && owns.iter().any(|(h, own)| h.inside(&t, *own))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "tap_wall_tests.rs"]
mod tests;
