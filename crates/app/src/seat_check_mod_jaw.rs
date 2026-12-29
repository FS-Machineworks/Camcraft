//! A block that is drawn in a jaw of a mod vise (#9966, `seat_check`). On the
//! machine it cannot stand there: the operator puts it against the jaw, nearer
//! to the cut, and every fixture check read it in the wrong place.
//!
//! - **The steel as it is.** A jaw is two boxes: the body, and the insert on its
//!   face, each with its own width and height. The drawn solid takes the wider
//!   of the two for both (`modvise::mesh`); a block can stand in that space.
//! - **The real pose of both.** A turned or tilted block is read as it stands,
//!   not by the box round it.
//! - **Each pair of a jaw and a block**, whether the vise has the stock or not:
//!   steel in steel is wrong beside a spare vise too.
//! - **The depth is the shortest way out**, mm. Up to [`TOL`] it is a touch.
//!
//! Provenance: the separating axis test for two boxes (public literature:
//! Gottschalk, Lin and Manocha, "OBBTree", 1996); our own code.

use super::{Finding, Scene};
use crate::accessory::Accessory;
use crate::geometry::{Point3, quat_rotate_point, transform_point};
use crate::held_stock::TOL;
use crate::modvise::JawParams;
use crate::schema::Location;

/// A box in space: its middle, and the three half edges as vectors.
struct Solid {
    mid: Point3,
    half: [Point3; 3],
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

/// `a` with the length 1; `None` for one with no direction.
fn unit(a: Point3) -> Option<Point3> {
    let len = dot(a, a).sqrt();
    (len > 1e-9).then(|| Point3::new(a.x / len, a.y / len, a.z / len))
}

impl Solid {
    /// The box from `lo` to `hi` in the frame `at`.
    fn new(at: &Location, lo: Point3, hi: Point3) -> Self {
        let mid = Point3::new(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y), 0.5 * (lo.z + hi.z));
        let edges = [
            Point3::new(0.5 * (hi.x - lo.x), 0.0, 0.0),
            Point3::new(0.0, 0.5 * (hi.y - lo.y), 0.0),
            Point3::new(0.0, 0.0, 0.5 * (hi.z - lo.z)),
        ];
        Self { mid: transform_point(mid, at.pos, at.rot), half: edges.map(|e| quat_rotate_point(at.rot, e)) }
    }

    /// How far it reaches from its middle along the unit direction `n`.
    fn reach(&self, n: Point3) -> f64 {
        self.half.iter().map(|h| dot(*h, n).abs()).sum()
    }

    /// How far it must move to be clear of `o`; zero or less when it is clear.
    fn depth_in(&self, o: &Solid) -> f64 {
        let apart = Point3::new(self.mid.x - o.mid.x, self.mid.y - o.mid.y, self.mid.z - o.mid.z);
        let faces = self.half.iter().chain(&o.half).filter_map(|h| unit(*h));
        // Edges against edges. For near parallel edges the faces give the answer.
        let directions = |s: &Solid| s.half.map(unit);
        let (mine, other) = (directions(self), directions(o));
        let edges = mine.iter().flatten().flat_map(|a| other.iter().flatten().filter_map(|b| unit(cross(*a, *b))));
        faces.chain(edges).map(|n| self.reach(n) + o.reach(n) - dot(apart, n).abs()).fold(f64::INFINITY, f64::min)
    }
}

/// The steel of jaw `j` at `at`: its body, and its insert.
fn steel_of(j: &JawParams, at: &Location) -> [Solid; 2] {
    let (x, face) = (j.centre_x(), j.face_y());
    let front = face - j.jaw_thickness;
    let part = |wide: f64, y0: f64, y1: f64, tall: f64| {
        Solid::new(at, Point3::new(x - 0.5 * wide, y0, 0.0), Point3::new(x + 0.5 * wide, y1, tall))
    };
    [part(j.body_width, front - j.body_length, front, j.body_height), part(j.jaw_width, front, face, j.jaw_height)]
}

/// One hold for each block of the setup and each mod vise jaw that it stands in.
pub(super) fn judge(s: &Scene, out: &mut Vec<Finding>) {
    for b in &s.tagged {
        let Some(Accessory::Block { length, width, height }) = b.def.accessory else { continue };
        let block = Solid::new(&b.at, Point3::new(-0.5 * length, -0.5 * width, 0.0), Point3::new(0.5 * length, 0.5 * width, height));
        for o in &s.tagged {
            let Some(jaw) = &o.def.mod_jaw else { continue };
            let deep = steel_of(jaw, &o.at).iter().map(|part| block.depth_in(part)).fold(0.0, f64::max);
            if deep <= TOL {
                continue;
            }
            let mut f = s.hold(&b.name);
            f.kind = "fixture_in_a_jaw";
            f.what = format!(
                "the block '{}' stands {deep:.3} mm in the mod vise jaw '{}'. On the machine it cannot stand there: move it clear of the jaw",
                b.name, o.name
            );
            out.push(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(at: Location) -> Solid {
        Solid::new(&at, Point3::new(-5.0, -5.0, -5.0), Point3::new(5.0, 5.0, 5.0))
    }

    /// Two edges that cross with no face between them: only an edge direction
    /// shows the gap.
    #[test]
    fn crossed_edges_are_read_by_their_own_direction() {
        let (s, c) = std::f64::consts::FRAC_PI_8.sin_cos();
        // One cube on its edge along X, one on its edge along Y, over it.
        let low = cube(Location { pos: Point3::ZERO, rot: [s, 0.0, 0.0, c] });
        let edge = 5.0 * std::f64::consts::SQRT_2;
        for (gap, want) in [(0.5, -0.5), (0.0, 0.0), (-0.5, 0.5)] {
            let high = cube(Location { pos: Point3::new(0.0, 0.0, 2.0 * edge + gap), rot: [0.0, s, 0.0, c] });
            assert!((high.depth_in(&low) - want).abs() < 1e-9, "{gap}: {}", high.depth_in(&low));
            assert!((low.depth_in(&high) - want).abs() < 1e-9, "{gap}: the other way round");
        }
    }

    /// A box that is all inside another one has the depth of the way out.
    #[test]
    fn a_box_all_inside_has_the_way_out() {
        let big = cube(Location::default());
        let at = Location::default();
        let small = Solid::new(&at, Point3::new(1.0, -1.0, -1.0), Point3::new(3.0, 1.0, 1.0));
        assert!((small.depth_in(&big) - 4.0).abs() < 1e-9, "{}", small.depth_in(&big));
    }
}
