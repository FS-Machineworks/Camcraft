//! Unit laws of the rapid proof (`stamp_rapid`, #6264).
//! Provenance: our own fixtures; no vendor material consulted.

use super::*;
use crate::cl::{Move, MoveKind, Toolpath};
use crate::geometry::Triangle;
use crate::multiaxis::stamp_between::{guard_between, sweep_proved};

const R: f64 = 1.0;
const TOL: f64 = 0.05;
const LYING: [f64; 3] = [0.0, 1.0, 0.0];

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

fn boxes(f: &[Triangle]) -> Vec<[f64; 6]> {
    f.iter()
        .map(|t| {
            let (a, b, c) = (t.a, t.b, t.c);
            [a.x.min(b.x).min(c.x), a.y.min(b.y).min(c.y), a.z.min(b.z).min(c.z),
             a.x.max(b.x).max(c.x), a.y.max(b.y).max(c.y), a.z.max(b.z).max(c.z)]
        })
        .collect()
}

/// A closed block x 4..6, y -5..5, z 0..2.5 (12 facets).
fn block() -> Vec<Triangle> {
    let (x0, x1, y0, y1, z0, z1) = (4.0, 6.0, -5.0, 5.0, 0.0, 2.5);
    let v = |i: usize| p(if i & 1 == 0 { x0 } else { x1 }, if i & 2 == 0 { y0 } else { y1 }, if i & 4 == 0 { z0 } else { z1 });
    let quads = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    quads
        .iter()
        .flat_map(|q| [Triangle::new(v(q[0]), v(q[1]), v(q[2])), Triangle::new(v(q[0]), v(q[2]), v(q[3]))])
        .collect()
}

fn proved(m: Motion) -> Sweep {
    let f = block();
    let b = boxes(&f);
    rapid_proved(m, R, TOL, &Mesh::new(&f, &b))
}

/// The rapid of the dogleg case: the lying column runs along +Y through
/// the block's Y span; the tip falls from (0, z 10) to (10, z 0).
fn dogleg() -> Motion {
    Motion { tip0: p(0.0, -20.0, 10.0), a0: LYING, tip1: p(10.0, -20.0, 0.0), a1: LYING }
}

#[test]
fn a_rapid_clear_on_its_straight_line_but_in_on_a_dogleg_is_not_proved() {
    let f = block();
    let b = boxes(&f);
    let mesh = Mesh::new(&f, &b);
    // The straight line passes 1.06 over the block's corner (6, 2.5):
    // the tip-linear sweep proves it.
    let m = dogleg();
    assert_eq!(sweep_proved(m, R, TOL, &f, &b, &mesh.bounds), Sweep::Clear);
    // Z first, then X: the dogleg's corner tip (5, z 0) runs its column
    // through the block.
    let c = p(5.0, -20.0 + R, 0.0);
    let flank_clear = crate::multiaxis::stamp_link::flank_clear;
    assert!(!flank_clear(c, LYING, R, TOL, &f, &b, &mesh.bounds), "the dogleg corner is in the block");
    assert_eq!(rapid_proved(m, R, TOL, &mesh), Sweep::Unproved);
}

#[test]
fn a_held_rapid_whose_ball_of_paths_stands_off_the_part_is_clear() {
    // Over the block: the lowest tip of the ball stands at z 15.
    let m = Motion { tip0: p(0.0, -20.0, 20.0), a0: LYING, tip1: p(10.0, -20.0, 20.0), a1: LYING };
    assert_eq!(proved(m), Sweep::Clear);
    // A retract straight off the block's top along its normal: the ball
    // stands on the far side of the top's plane.
    let m = Motion { tip0: p(5.0, -20.0, 2.5 + R), a0: LYING, tip1: p(5.0, -20.0, 12.5), a1: LYING };
    assert_eq!(proved(m), Sweep::Clear);
    // Along the top at contact height on one axis: no dogleg leaves the
    // line, and the column stands the radius off the top.
    let m = Motion { tip0: p(4.0, -20.0, 2.5 + R), a0: LYING, tip1: p(6.0, -20.0, 2.5 + R), a1: LYING };
    assert_eq!(proved(m), Sweep::Clear);
    // The same move 0.1 lower is in by more than the tolerance.
    let m = Motion { tip0: p(4.0, -20.0, 2.4 + R), a0: LYING, tip1: p(6.0, -20.0, 2.4 + R), a1: LYING };
    assert_eq!(proved(m), Sweep::Unproved);
}

#[test]
fn a_facet_wholly_inside_the_swept_columns_is_caught() {
    // The box of tips spans x 0..10, z 10..20; the columns run along +Y
    // through y 0, where a small facet stands 5 from every face.
    let f = [Triangle::new(p(5.0, 0.0, 15.0), p(5.1, 0.0, 15.0), p(5.0, 0.1, 15.0))];
    let b = boxes(&f);
    let m = Motion { tip0: p(0.0, -20.0, 10.0), a0: LYING, tip1: p(10.0, -20.0, 20.0), a1: LYING };
    assert_eq!(rapid_proved(m, R, TOL, &Mesh::new(&f, &b)), Sweep::Unproved);
    // Moved out of the columns' reach, it is clear.
    let f = [Triangle::new(p(5.0, 0.0, 25.0), p(5.1, 0.0, 25.0), p(5.0, 0.1, 25.0))];
    let b = boxes(&f);
    assert_eq!(rapid_proved(m, R, TOL, &Mesh::new(&f, &b)), Sweep::Clear);
}

#[test]
fn a_pose_turn_is_proved_only_above_the_part_with_both_poses_up() {
    let back = [0.0, -1.0, 0.0];
    let high = Motion { tip0: p(0.0, -20.0, 20.0), a0: LYING, tip1: p(2.0, -20.0, 20.0), a1: back };
    assert_eq!(proved(high), Sweep::Clear);
    // A swing beside the part, as `link_swings` makes it.
    let beside = Motion { tip0: p(0.0, -20.0, 1.0), a0: LYING, tip1: p(2.0, -20.0, 1.0), a1: back };
    assert_eq!(proved(beside), Sweep::Unproved);
    // A pose that points down at an end can reach under the tip.
    let down = Motion { a1: [0.0, 0.0, -1.0], ..high };
    assert_eq!(proved(down), Sweep::Unproved);
}

#[test]
fn a_bad_input_is_not_proved() {
    for a in [[0.0, 2.0, 0.0], [f64::NAN, 1.0, 0.0]] {
        let m = Motion { a0: a, a1: a, ..dogleg() };
        assert_eq!(proved(m), Sweep::Unproved, "{a:?}");
    }
    let m = Motion { tip1: p(f64::INFINITY, 0.0, 0.0), ..dogleg() };
    assert_eq!(proved(m), Sweep::Unproved);
}

#[test]
fn the_guard_refuses_the_dogleg_rapid_by_name() {
    let f = block();
    let mut high = Move::new(MoveKind::Rapid, p(0.0, -20.0, 30.0), p(0.0, -20.0, 10.0), None);
    high.axis = Some(LYING);
    let mut low = Move::new(MoveKind::Rapid, p(0.0, -20.0, 10.0), p(10.0, -20.0, 0.0), None);
    low.axis = Some(LYING);
    // The turn to the lying pose happens high over the block: proved.
    assert!(guard_between(&Toolpath::new(vec![high.clone()]), &f, R, TOL).is_ok());
    let e = guard_between(&Toolpath::new(vec![high, low]), &f, R, TOL).err().map(|e| e.to_string());
    let e = e.unwrap_or_default();
    assert!(e.contains("swarf rapid between its move ends at move 1"), "{e}");
}
