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
//! wall, and a smaller hole below it in the same span does not become one.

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

impl TappedHole {
    fn readable(&self) -> bool {
        let read = [self.xy[0], self.xy[1], self.radius, self.thread_radius, self.entry_z, self.floor_z];
        read.iter().all(|v| v.is_finite()) && self.radius > 0.0
    }

    /// The hole's own wall on the model (module doc); the declared radius
    /// where the model draws no wall that the thread can meet in the hole's
    /// span.
    fn own_wall<'a>(&self, facets: impl Iterator<Item = &'a Triangle>) -> Stand {
        let from_axis = |p: &[f64; 3]| (p[0] - self.xy[0]).hypot(p[1] - self.xy[1]);
        let walls: Vec<_> = facets
            .filter(|f| is_wall(f))
            .map(corners)
            .filter(|t| {
                let (lo, hi) = t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[2]), h.max(p[2])));
                hi > self.floor_z + WALL_TOL && lo < self.entry_z - WALL_TOL
            })
            .collect();
        let on = |t: &[[f64; 3]; 3], r: f64| t.iter().any(|p| (from_axis(p) - r).abs() <= WALL_TOL);
        // The widest wall that the thread can meet, never the narrowest: of
        // two holes the narrow one is the metal that must hold the post.
        let reach = self.radius.max(self.thread_radius) + WALL_TOL;
        let widest = |round: bool| {
            walls
                .iter()
                .filter_map(|t| {
                    let (lo, hi) = t.iter().map(from_axis).fold((f64::INFINITY, 0.0_f64), |(l, h), r| (l.min(r), h.max(r)));
                    (lo <= reach && (!round || hi - lo <= WALL_TOL)).then_some(lo)
                })
                .reduce(f64::max)
        };
        let own = if walls.iter().any(|t| on(t, self.radius)) {
            Some(self.radius)
        } else {
            // A facet of a cross bore has corners at many radii: a round
            // wall goes first.
            widest(true).or_else(|| widest(false))
        };
        let least = |whole: bool| {
            let r = own?;
            walls
                .iter()
                .filter(|t| on(t, r) && (!whole || t.iter().all(|p| (from_axis(p) - r).abs() <= WALL_SAG)))
                .map(|t| stand(t, self.xy))
                .reduce(|o, s| Stand { vertex: o.vertex.min(s.vertex), point: o.point.min(s.point) })
        };
        // A steep cone from the own wall down to a smaller one has corners on
        // the two: it is the own wall only where nothing else is.
        least(true).or_else(|| least(false)).unwrap_or(Stand { vertex: self.radius, point: self.radius })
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
mod tests {
    use super::*;
    use crate::geometry::Point3;

    /// The wall of a round hole of radius `r` about the origin, `n` sides.
    fn ring(r: f64, n: usize, lo: f64, hi: f64) -> Vec<Triangle> {
        let at = |k: usize, z: f64| {
            let a = k as f64 * std::f64::consts::TAU / n as f64;
            Point3::new(r * a.cos(), r * a.sin(), z)
        };
        (0..n)
            .flat_map(|k| [Triangle::new(at(k, lo), at(k, hi), at(k + 1, hi)), Triangle::new(at(k, lo), at(k + 1, hi), at(k + 1, lo))])
            .collect()
    }

    fn hole(radius: f64, floor_z: f64) -> TappedHole {
        TappedHole { xy: [0.0, 0.0], radius, thread_radius: 4.0, entry_z: 20.0, floor_z }
    }

    fn inside(h: TappedHole, model: &[Triangle]) -> usize {
        inside_the_tapped_wall(&[h], &[model], model).len()
    }

    #[test]
    fn a_smaller_hole_below_or_above_is_not_the_tapped_wall() {
        for (own, other) in [(4.0, 3.5), (3.4, 3.35)] {
            let below: Vec<_> = ring(own, 96, 12.0, 20.0).into_iter().chain(ring(other, 96, -2.0, 12.0)).collect();
            assert_eq!(inside(hole(own, 12.0), &below), 192, "{own} over {other}");
            // A record whose floor was moved down to the bottom of the tap.
            assert_eq!(inside(hole(own, 4.0), &below), 192, "{own} over {other}, floor at the tap's bottom");
            let above: Vec<_> = ring(own, 96, 0.0, 12.0).into_iter().chain(ring(other, 96, 12.0, 20.0)).collect();
            assert_eq!(inside(TappedHole { entry_z: 12.0, ..hole(own, 0.0) }, &above), 192, "{own} under {other}");
        }
    }

    #[test]
    fn a_wall_as_wide_as_the_tapped_one_stays_its_own() {
        // One hole declared at the nominal size and drawn at tap-drill size,
        // its record shorter than its wall.
        let long: Vec<_> = ring(3.4, 96, 12.0, 20.0).into_iter().chain(ring(3.4, 96, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(4.0, 12.0), &long), 0);
        // The same size with other, coarser sides, and a wider hole.
        let coarse: Vec<_> = ring(3.4, 96, 12.0, 20.0).into_iter().chain(ring(3.4, 32, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(3.4, 12.0), &coarse), 0);
        let wide: Vec<_> = ring(3.4, 96, 12.0, 20.0).into_iter().chain(ring(5.0, 96, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(3.4, 12.0), &wide), 0);
        // A stepped record names its narrow bore: the counterbore over it is wider.
        let stepped: Vec<_> = ring(5.0, 96, 12.0, 20.0).into_iter().chain(ring(3.4, 96, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(3.4, 0.0), &stepped), 0);
    }

    #[test]
    fn the_smaller_of_two_holes_is_never_the_tapped_wall() {
        // A record at the nominal radius, or under the two walls, whose span
        // has the two walls: the smaller one is not the thread's.
        for (own, other, radius) in [(3.4, 3.35, 4.0), (3.8, 3.35, 4.0), (3.5, 3.45, 3.4), (3.4, 3.35, 4.3)] {
            let model: Vec<_> = ring(own, 96, 12.0, 20.0).into_iter().chain(ring(other, 96, -2.0, 12.0)).collect();
            for floor in [4.0, -2.0] {
                assert_eq!(inside(hole(radius, floor), &model), 192, "{own} over {other}, record {radius} to {floor}");
            }
        }
        // A counterbore wider than the thread is not threaded: the hole
        // under it is the tapped one.
        let under: Vec<_> = ring(4.5, 96, 12.0, 20.0).into_iter().chain(ring(3.4, 96, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(4.0, 0.0), &under), 0);
    }

    #[test]
    fn a_cross_bore_or_a_steep_cone_does_not_move_the_wall() {
        // A facet of a cross bore: its nearest corner is at 3.7, wider than
        // the 3.4 mm wall and not round about this axis.
        let cross = Triangle::new(Point3::new(3.7, 0.0, 8.0), Point3::new(9.0, 0.0, 8.0), Point3::new(9.0, 0.5, 14.0));
        let crossed: Vec<_> = ring(3.4, 96, 0.0, 20.0).into_iter().chain([cross]).collect();
        assert_eq!(inside(hole(4.0, 0.0), &crossed), 0);
        // 4.0 mm, a cone of 0.5 mm over 6 mm (a lean under WALL_NZ), 3.5 mm.
        let at = |k: usize, r: f64, z: f64| {
            let a = k as f64 * std::f64::consts::TAU / 96.0;
            Point3::new(r * a.cos(), r * a.sin(), z)
        };
        let cone = (0..96).flat_map(|k| {
            [
                Triangle::new(at(k, 3.5, 6.0), at(k, 4.0, 12.0), at(k + 1, 4.0, 12.0)),
                Triangle::new(at(k, 3.5, 6.0), at(k + 1, 4.0, 12.0), at(k + 1, 3.5, 6.0)),
            ]
        });
        let coned: Vec<_> = ring(4.0, 96, 12.0, 20.0).into_iter().chain(cone).chain(ring(3.5, 96, -2.0, 6.0)).collect();
        assert_eq!(inside(hole(4.0, -2.0), &coned), 384, "the cone and the hole under it");
    }

    #[test]
    fn a_thread_that_the_model_draws_is_refused_at_a_nominal_record_only() {
        // The limit of the decision file: roots at 4.0, crests at 3.325.
        let drawn: Vec<_> = (0..16)
            .flat_map(|k| {
                let z = f64::from(k) * 1.25;
                ring(4.0, 96, z, z + 0.2).into_iter().chain(ring(3.325, 96, z + 0.6, z + 0.9))
            })
            .collect();
        assert_eq!(inside(hole(4.0, 0.0), &drawn), 16 * 192);
        assert_eq!(inside(hole(3.325, 0.0), &drawn), 0);
    }

    #[test]
    fn a_flat_in_a_hole_with_the_same_corners_stands_inside() {
        // An octagon on the same circle: its flats are 0.26 mm nearer.
        let flats: Vec<_> = ring(3.4, 96, 12.0, 20.0).into_iter().chain(ring(3.4, 8, 0.0, 12.0)).collect();
        assert_eq!(inside(hole(3.4, 12.0), &flats), 16);
    }

    #[test]
    fn a_hole_or_a_facet_that_is_not_finite_names_nothing() {
        let model = ring(3.4, 32, 0.0, 20.0);
        assert_eq!(inside(hole(f64::NAN, 0.0), &model), 0);
        let bad = Triangle::new(Point3::new(f64::NAN, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
        assert!(inside_the_tapped_wall(&[hole(3.4, 0.0)], &[&model], &[bad]).is_empty());
    }
}
