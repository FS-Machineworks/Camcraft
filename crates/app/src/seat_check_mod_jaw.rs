//! Steel of the table that is drawn in a jaw of a mod vise (#9966, #9984,
//! `seat_check`): a block, parallels, a step block. On the machine it cannot
//! stand there: the operator puts it against the jaw, nearer to the cut, and
//! every fixture check read it in the wrong place.
//!
//! - **The steel as it is.** A jaw is two boxes: the body, and the insert on its
//!   face, each with its own width and height. The drawn solid takes the wider
//!   of the two for both (`modvise::mesh`); steel can stand in that space.
//!   Parallels are two bars, and a step block is its steps: the room between the
//!   bars and over a low step is no steel.
//! - **The real pose of both.** Turned or tilted steel is read as it stands,
//!   not by the box round it.
//! - **Each pair of a jaw and an accessory**, whether the vise has the stock or
//!   not: steel in steel is wrong beside a spare vise too.
//! - **The depth is the shortest way out**, mm, of all of the steel out of all
//!   of the jaw ([`way_out`]). Steel that is in no part of the jaw by more than
//!   [`TOL`] is a touch.
//!
//! Provenance: the separating axis test for two boxes, and for boxes that move
//! (public literature: Gottschalk, Lin and Manocha, "OBBTree", 1996; Ericson,
//! "Real-Time Collision Detection", 2005); our own code.

use super::{Finding, Scene};
use crate::accessory::Accessory;
use crate::geometry::{Point3, quat_rotate_point, transform_point};
use crate::held_stock::{Range, TOL};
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

    /// From the middle of `o` to its own.
    fn from(&self, o: &Solid) -> Point3 {
        Point3::new(self.mid.x - o.mid.x, self.mid.y - o.mid.y, self.mid.z - o.mid.z)
    }

    /// The directions along which two boxes can be apart: the faces of the two,
    /// and an edge of the one against an edge of the other. For near parallel
    /// edges the faces give the answer.
    fn axes(&self, o: &Solid) -> Vec<Point3> {
        let directions = |s: &Solid| s.half.map(unit);
        let (mine, other) = (directions(self), directions(o));
        let edges = mine.iter().flatten().flat_map(|a| other.iter().flatten().filter_map(|b| unit(cross(*a, *b))));
        mine.iter().chain(&other).flatten().copied().chain(edges).collect()
    }

    /// How far it must move to be clear of `o`; zero or less when it is clear.
    fn depth_in(&self, o: &Solid) -> f64 {
        let apart = self.from(o);
        self.axes(o).into_iter().map(|n| self.reach(n) + o.reach(n) - dot(apart, n).abs()).fold(f64::INFINITY, f64::min)
    }

    /// Between which distances along the unit direction `d` it is in `o`.
    fn meets_along(&self, o: &Solid, d: Point3) -> Option<Range> {
        let (apart, mut in_it) = (self.from(o), (f64::NEG_INFINITY, f64::INFINITY));
        for n in self.axes(o) {
            let (room, off, rate) = (self.reach(n) + o.reach(n), dot(apart, n), dot(d, n));
            if rate.abs() < 1e-9 {
                // It moves along this side. A touch of the side is no contact.
                if off.abs() >= room - TOL {
                    return None;
                }
                continue;
            }
            let (a, b) = ((-room - off) / rate, (room - off) / rate);
            in_it = (in_it.0.max(a.min(b)), in_it.1.min(a.max(b)));
        }
        (in_it.1 > in_it.0).then_some(in_it)
    }
}

/// The shortest straight move that takes all of `steel` out of all of `jaw`,
/// along a face or an edge of the two, mm. One box alone can come out into the
/// next one: the insert into the body, a bar into the place of the other. A jaw
/// stands on its base, so nothing goes out down through it (`up` is its height).
fn way_out(steel: &[Solid], jaw: &[Solid], up: Point3) -> f64 {
    // The boxes of each side have one pose, so the first two have all directions.
    let (Some(one), Some(two)) = (steel.first(), jaw.first()) else { return 0.0 };
    let ways = one.axes(two).into_iter().flat_map(|d| [d, Point3::new(-d.x, -d.y, -d.z)]).filter(|d| dot(*d, up) > -1e-9);
    ways.map(|d| {
        let mut full: Vec<Range> = steel.iter().flat_map(|s| jaw.iter().filter_map(move |j| s.meets_along(j, d))).collect();
        full.sort_by(|a, b| a.0.total_cmp(&b.0));
        full.iter().fold(0.0, |gone, r| if r.0 <= gone + TOL { r.1.max(gone) } else { gone })
    })
    .fold(f64::INFINITY, f64::min)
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

/// The boxes of accessory `a` at `at`, in the frames of `accessory::mesh`, and
/// its word and verb. `None` for a kind that this law does not read.
fn boxes_of(a: &Accessory, at: &Location) -> Option<(Vec<Solid>, &'static str, &'static str)> {
    // Centred in x, on its own floor.
    let part = |long: f64, y0: f64, y1: f64, tall: f64| {
        Solid::new(at, Point3::new(-0.5 * long, y0, 0.0), Point3::new(0.5 * long, y1, tall))
    };
    Some(match *a {
        Accessory::Block { length, width, height } => (vec![part(length, -0.5 * width, 0.5 * width, height)], "block", "stands"),
        Accessory::Parallels { height, thickness, length, spacing } => {
            let (near, far) = (0.5 * spacing, 0.5 * spacing + thickness);
            (vec![part(length, -far, -near, height), part(length, near, far, height)], "parallels", "stand")
        }
        // Each step with all the steel behind it at its height.
        Accessory::StepBlock { steps, rise, run, width } => {
            let step = |i: u32| part(width, f64::from(i) * run, f64::from(steps) * run, f64::from(i + 1) * rise);
            ((0..steps).map(step).collect(), "step block", "stands")
        }
        _ => return None,
    })
}

/// One hold for each accessory of the setup and each mod vise jaw that it
/// stands in.
pub(super) fn judge(s: &Scene, out: &mut Vec<Finding>) {
    for b in &s.tagged {
        let Some((steel, word, verb)) = b.def.accessory.as_ref().and_then(|a| boxes_of(a, &b.at)) else { continue };
        for o in &s.tagged {
            let Some(jaw) = &o.def.mod_jaw else { continue };
            let jaw = steel_of(jaw, &o.at);
            if !steel.iter().any(|s| jaw.iter().any(|j| s.depth_in(j) > TOL)) {
                continue;
            }
            let deep = way_out(&steel, &jaw, quat_rotate_point(o.at.rot, Point3::new(0.0, 0.0, 1.0)));
            let (it, them) = if verb == "stand" { ("they", "them") } else { ("it", "it") };
            let mut f = s.hold(&b.name);
            f.kind = "fixture_in_a_jaw";
            f.what = format!(
                "the {word} '{}' {verb} {deep:.3} mm in the mod vise jaw '{}'. On the machine {it} cannot stand there: move {them} clear of the jaw",
                b.name, o.name
            );
            out.push(f);
        }
    }
}

#[cfg(test)]
#[path = "seat_check_mod_jaw_tests.rs"]
mod tests;
