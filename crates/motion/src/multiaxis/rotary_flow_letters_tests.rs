//! #7523 slice 2: a turn past the letters' pole is cut there; the
//! controller then walks the circle the seat proved.

use super::*;
use crate::cl::MoveKind;

const DEG: f64 = std::f64::consts::PI / 180.0;

/// The radial pose at `deg` about X (the bar of the app's fixtures).
fn about_x(deg: f64) -> [f64; 3] {
    [0.0, (deg * DEG).cos(), (deg * DEG).sin()]
}

/// A feed on a radius-2.51 ring about X from `d0` to `d1` degrees, held
/// before at the pose of `d0`.
fn turn(d0: f64, d1: f64, pose: impl Fn(f64) -> [f64; 3]) -> Vec<Move> {
    let at = |d: f64| {
        let p = pose(d);
        Point3::new(p[0] * 2.51 + 1.0, p[1] * 2.51, p[2] * 2.51)
    };
    let mut held = Move::new(MoveKind::Feed, at(d0), at(d0), Some(100.0));
    held.axis = Some(pose(d0));
    let mut m = Move::new(MoveKind::Feed, at(d0), at(d1), Some(100.0));
    m.axis = Some(pose(d1));
    vec![held, m]
}

/// The largest angle (rad) between the letters' walk of each move and the
/// great circle between its poses.
fn off_circle(moves: &[Move]) -> f64 {
    let mut held = moves[0].axis.map(p3);
    let mut worst = 0.0f64;
    for m in moves {
        let (a, b) = (held.unwrap(), m.axis.map(p3).unwrap());
        held = Some(b);
        let (la, lb) = (axis_to_angles([a.x, a.y, a.z]), axis_to_angles([b.x, b.y, b.z]));
        for k in 0..=64 {
            let u = f64::from(k) / 64.0;
            let l = [la[0] + (lb[0] - la[0]) * u, la[1] + (lb[1] - la[1]) * u, 0.0];
            worst = worst.max(angle(p3(angles_to_axis(l).unwrap()), slerp(a, b, u)));
        }
    }
    worst
}

#[test]
fn a_turn_past_the_pole_is_cut_there_and_its_letters_keep_the_circle() {
    // 187.5 -> 180 degrees ends on the pole (the axis along -Y): the B
    // letter flips 180 -> 0 over the move. 187.5 -> 172.5 passes it.
    for (d0, d1, pieces) in [(187.5, 180.0, 3), (187.5, 172.5, 4), (-7.5, 7.5, 4), (180.0, 187.5, 3)] {
        let moves = turn(d0, d1, about_x);
        assert!(off_circle(&moves) > 0.05, "{d0} -> {d1}: the letters leave the circle uncut");
        let out = walk_letters("Rotary Flow", moves.clone()).unwrap();
        assert_eq!(out.len(), pieces, "{d0} -> {d1}: {out:#?}");
        assert!(off_circle(&out) < 1e-7, "{d0} -> {d1}: {}", off_circle(&out));
        // The pieces are the proved motion: one line, one circle, the same ends.
        let (m, last) = (&moves[1], out.last().unwrap());
        assert_eq!((out[1].from, last.to, last.axis), (m.from, m.to, m.axis));
        for p in &out[1..] {
            let (ab, ap) = (m.to - m.from, p.to - m.from);
            assert!(ab.cross(ap).dot(ab.cross(ap)).sqrt() < 1e-12, "{p:?} is off the line");
            let a = p3(p.axis.unwrap());
            let (t, ta, tb) = (angle(p3(about_x(d0)), p3(about_x(d1))), angle(p3(about_x(d0)), a), angle(a, p3(about_x(d1))));
            assert!((ta + tb - t).abs() < 1e-9, "{p:?} is off the circle");
        }
    }
}

#[test]
fn a_turn_the_letters_follow_is_left_whole() {
    for (d0, d1) in [(172.5, 180.0), (7.5, 0.0), (-82.5, -90.0), (90.0, 97.5)] {
        let moves = turn(d0, d1, about_x);
        assert_eq!(walk_letters("Rotary Flow", moves.clone()).unwrap(), moves, "{d0} -> {d1}");
    }
}

#[test]
fn a_turn_through_the_b_wrap_is_refused_by_name() {
    // About Y the axis is (sin, 0, cos): B wraps from 180 to -180 under the bar.
    let about_y = |d: f64| [(d * DEG).sin(), 0.0, (d * DEG).cos()];
    let e = walk_letters("Rotary Flow", turn(172.5, 187.5, about_y)).unwrap_err().to_string();
    assert!(e.contains("Rotary Flow: move 1 turns the tool") && e.contains("B wraps through 180 degrees"), "{e}");
}
