//! #8171: a turn past the letters' pole is cut there; the controller
//! then walks the circle the seat proved. Every other move is left whole.
//!
//! Provenance: our own fixture.

use super::*;
use crate::cl::MoveKind;

const DEG: f64 = std::f64::consts::PI / 180.0;

/// The radial pose at `deg` about X: `0` is the pole `+Y`.
fn about_x(deg: f64) -> [f64; 3] {
    [0.0, (deg * DEG).cos(), (deg * DEG).sin()]
}

/// A move of `kind` on a radius-2.51 ring about X from `d0` to `d1`
/// degrees, held before at the pose of `d0`.
fn turn_of(kind: MoveKind, d0: f64, d1: f64, pose: impl Fn(f64) -> [f64; 3]) -> Vec<Move> {
    let at = |d: f64| {
        let p = pose(d);
        Point3::new(p[0] * 2.51 + 1.0, p[1] * 2.51, p[2] * 2.51)
    };
    let feed = (kind == MoveKind::Feed).then_some(100.0);
    let mut held = Move::new(kind, at(d0), at(d0), feed);
    held.axis = Some(pose(d0));
    let mut m = Move::new(kind, at(d0), at(d1), feed);
    m.axis = Some(pose(d1));
    vec![held, m]
}

fn turn(d0: f64, d1: f64, pose: impl Fn(f64) -> [f64; 3]) -> Vec<Move> {
    turn_of(MoveKind::Rapid, d0, d1, pose)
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
    for kind in [MoveKind::Rapid, MoveKind::Feed] {
        for (d0, d1, pieces) in [(187.5, 180.0, 3), (187.5, 172.5, 4), (-7.5, 7.5, 4), (180.0, 187.5, 3)] {
            let moves = turn_of(kind, d0, d1, about_x);
            assert!(off_circle(&moves) > 0.05, "{d0} -> {d1}: the letters leave the circle uncut");
            let out = split_at_poles(moves.clone()).unwrap();
            assert_eq!(out.len(), pieces, "{d0} -> {d1}: {out:#?}");
            assert!(off_circle(&out) < 1e-7, "{d0} -> {d1}: {}", off_circle(&out));
            // The pieces are the proved motion: one line, one circle, the
            // same ends, the same kind and feed.
            let (m, last) = (&moves[1], out.last().unwrap());
            assert_eq!((out[1].from, last.to, last.axis), (m.from, m.to, m.axis));
            for p in &out[1..] {
                assert_eq!((p.kind, p.feed), (m.kind, m.feed));
                let (ab, ap) = (m.to - m.from, p.to - m.from);
                assert!(ab.cross(ap).dot(ab.cross(ap)).sqrt() < 1e-12, "{p:?} is off the line");
                let a = p3(p.axis.unwrap());
                let (t, ta, tb) = (angle(p3(about_x(d0)), p3(about_x(d1))), angle(p3(about_x(d0)), a), angle(a, p3(about_x(d1))));
                assert!((ta + tb - t).abs() < 1e-9, "{p:?} is off the circle");
            }
        }
    }
}

#[test]
fn a_turn_the_letters_follow_is_left_whole() {
    for (d0, d1) in [(172.5, 180.0), (7.5, 0.0), (-82.5, -90.0), (90.0, 97.5), (30.0, 60.0)] {
        let moves = turn(d0, d1, about_x);
        assert_eq!(split_at_poles(moves.clone()).unwrap(), moves, "{d0} -> {d1}");
    }
}

/// A turn whose letters leave the circle with no pole on it (the `B`
/// wrap at 180 degrees, met by a part turned about Y) is left as it
/// stands: this law takes a stray away, it never refuses a program.
#[test]
fn a_turn_through_the_b_wrap_is_left_whole() {
    let about_y = |d: f64| [(d * DEG).sin(), 0.0, (d * DEG).cos()];
    let moves = turn(172.5, 187.5, about_y);
    assert!(off_circle(&moves) > 0.05, "the wrap leaves the circle");
    assert_eq!(split_at_poles(moves.clone()).unwrap(), moves);
}

/// Where a turn is cut, the tip and the pose are cut at the SAME share of
/// the move: the pieces are the proved motion only so. The pole off the
/// middle (-5 -> +10 degrees: +Y at a third; 190 -> 175: -Y at two thirds).
#[test]
fn each_piece_ends_its_tip_and_its_pose_at_one_share_of_the_turn() {
    for (d0, d1) in [(-5.0, 10.0), (190.0, 175.0), (-1.0, 14.0)] {
        let moves = turn(d0, d1, about_x);
        let m = moves[1];
        let (a, b) = (p3(about_x(d0)), p3(about_x(d1)));
        let out = split_at_poles(moves).unwrap();
        assert_eq!(out.len(), 4, "{d0} -> {d1}: {out:#?}");
        let line = m.to - m.from;
        for p in &out[1..] {
            let tip = (p.to - m.from).dot(line) / line.dot(line);
            let pose = angle(a, p3(p.axis.unwrap())) / angle(a, b);
            assert!((tip - pose).abs() < 1e-9, "{d0} -> {d1}: the tip ends at {tip}, the pose at {pose}: {p:?}");
        }
        let pole = if d0 > 90.0 { (180.0 - d0) / (d1 - d0) } else { (0.0 - d0) / (d1 - d0) };
        let flip = &out[2];
        assert_eq!(flip.from, flip.to, "the flip does not travel");
        let at = (flip.to - m.from).dot(line) / line.dot(line);
        assert!((at - pole).abs() < 1e-9, "{d0} -> {d1}: the flip stands at {at}, the pole at {pole}");
    }
}

/// An arc and a move with no pose are left whole, and the pose the moves
/// hold carries across a move that states none: the turn after it, in
/// place through the pole, is the one cut.
#[test]
fn an_arc_and_an_unposed_move_are_left_whole() {
    let moves = turn(-7.5, 7.5, about_x);
    let mut arc = moves[1];
    arc.arc = Some(crate::cl::ArcMove { center: crate::geo2d::Point2::new(1.0, 0.0), ccw: true, plane: crate::cl::ArcPlane::Yz });
    assert_eq!(split_at_poles(vec![moves[0], arc]).unwrap(), vec![moves[0], arc]);
    let mut bare = moves[1];
    bare.axis = None;
    bare.to = bare.from;
    let mut next = moves[1];
    next.from = next.to;
    let out = split_at_poles(vec![moves[0], bare, next]).unwrap();
    assert_eq!(&out[..2], &[moves[0], bare]);
    assert_eq!(out.len(), 5, "{out:#?}");
    let walked: Vec<Move> = std::iter::once(out[0]).chain(out[2..].iter().copied()).collect();
    assert!(off_circle(&walked) < 1e-7);
    assert!(out[2..].iter().all(|m| m.from == next.from && m.to == next.to), "a turn in place stays in place: {out:#?}");
}

/// A turn through the pole whose pieces would still leave the circle is
/// left as it stands, as on main: the first pose reads `x = -0` under the
/// bar (`B = -180`), the cut poses `x = +0` (`B = 180`), so the first piece
/// would wrap `B` through 0.
#[test]
fn a_turn_whose_pieces_still_leave_the_circle_is_left_whole() {
    let mut moves = turn(187.5, 172.5, about_x);
    for m in &mut moves[..1] {
        m.axis = m.axis.map(|a| [-0.0, a[1], a[2]]);
    }
    assert!(off_circle(&moves) > 0.05, "the turn leaves the circle uncut");
    assert_eq!(split_at_poles(moves.clone()).unwrap(), moves);
}
