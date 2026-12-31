//! The walls that a tap's thread does not own (#10189): on the axis of a tapped hole, the facets that stand nearer than the wall of that hole - a smaller lower (or upper) bore of a stepped hole. Our own geometry (plan distance and chord sagitta about the axis) on the common tapping practice that a tap cuts its thread into the one hole drilled for it; no vendor source.
//!
//! A tap is judged at its thread's core, because the ring from the core to
//! the major diameter is the thread that it cuts. That reading is right on
//! the wall of the tapped hole only. In a smaller hole on the same axis the
//! same ring is part metal, also where the core fits the smaller hole.
//!
//! The wall of the hole is read from the MODEL, as ONE cylinder
//! ([`super::tap_ring`]): the round wall on the declared radius, else the
//! widest one between the entry and the floor of the hole that the thread can
//! meet. A second round wall at a different radius is never a part of it,
//! whatever the meshes of the two are. So a hole declared at its thread's
//! nominal size, on a model that draws it at tap-drill size, keeps its own
//! wall, and a smaller hole below it in the same span does not become one.
//! Only a hole with no round wall at all (a taper) is read facet by facet.

use super::hole_wall::{WALL_SAG, nearest};
use super::swept::seg_dist;
use super::tap_ring::{FIT_TOL, Ring, Side, drafts, median, rings};
use crate::geometry::{Point3, Triangle};

/// How much nearer than the hole's own wall a facet may stand and still be
/// that wall, mm: the gouge tolerance's size, far over the rounding of an
/// STL vertex.
pub(super) const WALL_TOL: f64 = 0.01;

/// How far a facet's normal may lean out of the plane square to the axis
/// and still be a wall (sine of the lean).
pub(super) const WALL_NZ: f64 = 0.1;

/// The sagitta of a side of a 12-gon, as a share of its radius: a coarser
/// ring than this beside a finer one is a flat, not a mesh of the hole.
const COARSEST: f64 = 0.0341;

/// Two radii nearer than this are one, mm.
const SAME_R: f64 = 1e-3;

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

/// The wall that the thread owns: a cylinder, and the sides of its mesh.
struct Own {
    c: [f64; 2],
    r: f64,
    /// How far a side may stand inside the circle, mm.
    sag: f64,
    chords: Vec<Side>,
}

fn corners(f: &Triangle) -> [[f64; 3]; 3] {
    [[f.a.x, f.a.y, f.a.z], [f.b.x, f.b.y, f.b.z], [f.c.x, f.c.y, f.c.z]]
}

/// The lowest and the highest corner.
fn span(t: &[[f64; 3]; 3]) -> [f64; 2] {
    [t[0][2].min(t[1][2]).min(t[2][2]), t[0][2].max(t[1][2]).max(t[2][2])]
}

/// Whether the facet stands parallel to the axis: it leans in or out by the
/// tolerance or less over its own height.
fn is_upright(t: &[[f64; 3]; 3]) -> bool {
    let p = |k: usize| Point3::new(t[k][0], t[k][1], t[k][2]);
    let n = (p(1) - p(0)).cross(p(2) - p(0));
    let [lo, hi] = span(t);
    hi > lo && (hi - lo) * n.z.abs() <= WALL_TOL * n.x.hypot(n.y)
}

fn is_wall(f: &Triangle) -> bool {
    let n = (f.b - f.a).cross(f.c - f.a);
    let len = n.dot(n).sqrt();
    len > 1e-12 && n.z.abs() <= WALL_NZ * len
}

impl TappedHole {
    fn readable(&self) -> bool {
        let read = [self.xy[0], self.xy[1], self.radius, self.thread_radius, self.entry_z, self.floor_z, self.bottom_z];
        read.iter().all(|v| v.is_finite()) && self.radius > 0.0
    }

    /// The hole's own wall on the model (module doc); the declared radius
    /// where the model draws no wall that the thread can meet in the hole's
    /// span.
    fn own_wall<'a>(&self, facets: impl Iterator<Item = &'a Triangle>) -> Own {
        // A wall under the end of the tap is not cut: it names nothing.
        let end = self.floor_z.max(self.bottom_z);
        let every: Vec<&Triangle> = facets.filter(|f| is_wall(f)).collect();
        let walls: Vec<&Triangle> = every
            .iter()
            .copied()
            .filter(|f| f.a.z.max(f.b.z).max(f.c.z) > end + WALL_TOL && f.a.z.min(f.b.z).min(f.c.z) < self.entry_z - WALL_TOL)
            .collect();
        // The widest wall that the thread can meet, never the narrowest: of
        // two holes the narrow one is the metal that must hold the post.
        let reach = self.radius.max(self.thread_radius) + WALL_TOL;
        let on = |r: f64| (r - self.radius).abs() <= WALL_TOL;
        let read = rings(walls.iter().copied(), self.xy, reach);
        read.iter()
            .filter(|w| w.r <= reach)
            .reduce(|a, b| {
                let first = match (on(a.r), on(b.r)) {
                    (true, false) => true,
                    (false, true) => false,
                    _ if (a.r - b.r).abs() > SAME_R => a.r > b.r,
                    _ => a.cover >= b.cover,
                };
                if first { a } else { b }
            })
            .map_or_else(
                || self.own_taper(&walls, reach),
                |w| {
                    // A hole with draft that is wider than the cylinder is
                    // the wall, by the same rule as a wider cylinder.
                    let draft = if on(w.r) { Vec::new() } else { drafts(&walls, w.c, w.r + 2.0 * WALL_TOL, reach) };
                    if let Some(own) = self.own_taper(&draft, reach) {
                        return Some(own);
                    }
                    Some(Self::as_circle(w, w.r, &rings(every.iter().copied(), self.xy, reach)))
                },
            )
            .unwrap_or_else(|| {
                // No wall stands in the span: the plate over the floor is away, or
                // it has a wide counterbore only. The declared radius is the wall,
                // and the hole under the floor that has it draws its sides.
                let all = rings(every.iter().copied(), self.xy, reach);
                let near = all.iter().filter(|o| o.r >= self.radius - WALL_TOL).reduce(|a, b| if a.r <= b.r { a } else { b });
                near.map_or(Own { c: self.xy, r: self.radius, sag: WALL_SAG, chords: Vec::new() }, |o| Self::as_circle(o, self.radius.min(o.r), &all))
            })
    }

    /// The own wall on the axis of the cylinder `w`, at the radius `r`, with the
    /// sides of each cylinder of `all` that is no smaller hole on that axis.
    fn as_circle(w: &Ring, r: f64, all: &[Ring]) -> Own {
        let sag = median(w.chords.iter().map(|s| s.sag(w.c, w.r)).collect()).max(WALL_SAG);
        // Two bodies, or two bands of one mesh, can draw one cylinder,
        // also over the entry and under the floor of the record. The
        // side of a wider hole on this axis is no smaller hole either.
        let same = |o: &&Ring| (o.c[0] - w.c[0]).hypot(o.c[1] - w.c[1]) + (r - o.r).max(0.0) <= WALL_TOL;
        let chords = all.iter().filter(same).flat_map(|o| o.chords.iter().copied()).collect();
        let mut own = Own { c: w.c, r, sag, chords };
        // A flat with its two ends on the circle is no side of it.
        let round: Vec<Side> = own.chords.iter().filter(|s| s.sag(own.c, own.r) <= own.sag_at(s.z) + FIT_TOL).copied().collect();
        own.chords = round;
        own
    }

    /// The own wall where no round wall stands in the span: the nearest
    /// corner of the facets that meet the declared radius, else of those
    /// whose nearest corner is the widest. `None` where no facet does.
    fn own_taper(&self, walls: &[&Triangle], reach: f64) -> Option<Own> {
        let read: Vec<([f64; 3], f64)> = walls
            .iter()
            .map(|f| corners(f))
            .map(|t| (t.map(|p| (p[0] - self.xy[0]).hypot(p[1] - self.xy[1])), nearest(&t, self.xy)))
            .collect();
        let least = |r: &[f64; 3]| r[0].min(r[1]).min(r[2]);
        let on = |r: f64| read.iter().filter(move |w| w.0.iter().any(|c| (c - r).abs() <= WALL_TOL));
        let named = if on(self.radius).next().is_some() {
            Some(self.radius)
        } else {
            read.iter().map(|w| least(&w.0)).filter(|r| *r <= reach).reduce(f64::max)
        };
        let stand = named.and_then(|r| on(r).map(|w| (least(&w.0), w.1)).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))));
        stand.map(|(r, point)| Own { c: self.xy, r, sag: (r - point).max(WALL_SAG), chords: Vec::new() })
    }
}

impl Own {
    /// Whether the facet `t` stands inside this wall. A point nearer than
    /// the circle is of the wall only on a side of it, so the mesh of the
    /// hole, and what cuts into it (a pocket, a cross bore), is not inside.
    fn has_inside(&self, t: &[[f64; 3]; 3]) -> bool {
        let near = nearest(t, self.c);
        let limit = self.r - WALL_TOL;
        if near >= limit {
            return false;
        }
        let p = t.map(|p| [p[0], p[1]]);
        let edges = [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].map(|(a, b)| (a, b, seg_dist(self.c, a, b)));
        if edges.iter().all(|e| near < e.2 - 1e-9) {
            return true; // a lid over the axis
        }
        // A side is the wall at its own height only: a coarse side over or under
        // a smaller hole does not speak for it. A cone or a floor starts at the
        // end of a side, so it only has to touch it.
        let [lo, hi] = span(t);
        let shared = if is_upright(t) { 1e-6 } else { -1e-6 };
        let here: Vec<&Side> = self.chords.iter().filter(|s| s.z[1].min(hi) - s.z[0].max(lo) > shared).collect();
        let far = |q: [f64; 2]| (q[0] - self.c[0]).hypot(q[1] - self.c[1]);
        let on_circle = |q: [f64; 2]| far(q) >= limit;
        if p.iter().any(|q| !on_circle(*q) && !here.iter().any(|s| s.has(*q))) {
            return true;
        }
        edges.iter().any(|&(a, b, low)| {
            // Along one side, or away from the hole: its nearest point is an end.
            let clear = low >= limit || low >= far(a).min(far(b)) - 1e-6 || here.iter().any(|s| s.has(a) && s.has(b));
            let side = on_circle(a) && on_circle(b) && self.r - low <= self.sag_at(span(t)) + FIT_TOL;
            !(clear || side)
        })
    }

    /// The deepest side at the height `lo` to `hi`: a coarse mesh of the hole has
    /// its own sagitta, and a flat among finer sides has not.
    fn sag_at(&self, [lo, hi]: [f64; 2]) -> f64 {
        let here = self.chords.iter().filter(|s| s.z[1].min(hi) - s.z[0].max(lo) > 1e-6);
        self.sag.max(median(here.map(|s| s.sag(self.c, self.r)).collect()).min(COARSEST * self.r))
    }
}

/// The facets of `judged` that stand inside the wall of one of the tapped
/// `holes`: metal that the thread of that hole does not own. The wall is
/// read on `model`, all the bodies that can draw it. A facet or a hole that
/// is not finite owns nothing here: the solid law refuses it by name.
#[must_use]
pub fn inside_the_tapped_wall(holes: &[TappedHole], model: &[&[Triangle]], judged: &[Triangle]) -> Vec<Triangle> {
    let owns: Vec<Own> = holes
        .iter()
        .filter(|h| h.readable())
        .map(|h| h.own_wall(model.iter().flat_map(|m| m.iter())))
        .collect();
    judged
        .iter()
        .filter(|f| {
            let t = corners(f);
            t.iter().flatten().all(|v| v.is_finite()) && owns.iter().any(|own| own.has_inside(&t))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "tap_ring_tests.rs"]
mod ring_tests;
#[cfg(test)]
#[path = "tap_wall_tests.rs"]
mod tests;
