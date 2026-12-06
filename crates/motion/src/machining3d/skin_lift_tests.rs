//! #5680: the pass-end lift beside a wall with stock ahead feeds through it.

use super::*;
use camcraft_sim::verify::{Warning, convict_rapids_through_leave};

fn tri(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Triangle {
    Triangle::new(Point3::new(a[0], a[1], a[2]), Point3::new(b[0], b[1], b[2]), Point3::new(c[0], c[1], c[2]))
}

/// The issue's part: a base top at Z15 and a 60 x 40 tower to Z75.
fn tower() -> Vec<Triangle> {
    let (x0, x1, y0, y1, z0, z1) = (-30.0, 30.0, -20.0, 20.0, 15.0, 75.0);
    let quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| [tri(a, b, c), tri(a, c, d)];
    let mut f = Vec::new();
    f.extend(quad([-80.0, -80.0, z0], [80.0, -80.0, z0], [80.0, 80.0, z0], [-80.0, 80.0, z0]));
    f.extend(quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]));
    f.extend(quad([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]));
    f.extend(quad([x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]));
    f.extend(quad([x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]));
    f.extend(quad([x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]));
    f
}

fn mv(kind: MoveKind, from: [f64; 3], to: [f64; 3]) -> Move {
    let feed = (kind != MoveKind::Rapid).then_some(3600.0);
    Move::new(kind, Point3::new(from[0], from[1], from[2]), Point3::new(to[0], to[1], to[2]), feed)
}

/// A pass along the tower's wall at X-55 (axis 25 from it), the lift at
/// its end, the hop and a drop at the wall again.
fn issue_path() -> Toolpath {
    let mut p = Toolpath::default();
    p.moves.push(mv(MoveKind::Feed, [-55.0, -40.0, 15.001], [-55.0, 0.0, 15.001]));
    p.moves.push(mv(MoveKind::Rapid, [-55.0, 0.0, 15.001], [-55.0, 0.0, 100.0]));
    p.moves.push(mv(MoveKind::Rapid, [-55.0, 0.0, 100.0], [-54.995, 10.0, 100.0]));
    p.moves.push(mv(MoveKind::Rapid, [-54.995, 10.0, 100.0], [-54.995, 10.0, 15.001]));
    p.moves.push(mv(MoveKind::Rapid, [-54.995, 10.0, 15.001], [-120.0, 10.0, 15.001]));
    p.moves.push(mv(MoveKind::Rapid, [-120.0, 10.0, 15.001], [-120.0, 10.0, 100.0]));
    p
}

fn law(prior: f64) -> LeaveLaw {
    match LeaveLaw::of(25.0, prior, 0.0, 15.6) {
        Some(l) => l,
        None => panic!("the skin law stands for a leave of {prior} ahead"),
    }
}

#[test]
fn the_lift_and_the_drop_at_the_wall_feed_through_the_skin() {
    let f = tower();
    let mut p = issue_path();
    let n = feed_through_skin(&mut p, &f, &law(0.3), None, f64::NEG_INFINITY, 1200.0);
    assert_eq!(n, 2);
    let k: Vec<(MoveKind, f64, f64)> = p.moves.iter().map(|m| (m.kind, m.from.z, m.to.z)).collect();
    let top = 75.0 + 0.3 + SKIN_CLEAR;
    assert_eq!(k[1], (MoveKind::Feed, 15.001, top));
    assert_eq!(k[2], (MoveKind::Rapid, top, 100.0));
    assert_eq!(k[4], (MoveKind::Rapid, 100.0, top));
    assert_eq!(k[5], (MoveKind::Feed, top, 15.001));
    assert_eq!(p.moves[1].feed, Some(1200.0));
    // The lift out in the open is untouched.
    assert_eq!(k[7], (MoveKind::Rapid, 15.001, 100.0));
    assert_eq!(p.moves.len(), 8);
    assert!(p.notes.iter().any(|n| n == SKIN_FED));
    // The moves still chain end to start.
    for w in p.moves.windows(2) {
        assert_eq!(w[0].to, w[1].from);
    }
}

#[test]
fn stock_no_operation_faced_raises_the_feed_stretch() {
    let f = tower();
    let mut p = issue_path();
    feed_through_skin(&mut p, &f, &law(2.0), None, 80.0, 1200.0);
    assert_eq!((p.moves[1].kind, p.moves[1].to.z), (MoveKind::Feed, 80.0 + SKIN_CLEAR));
}

#[test]
fn the_fed_path_is_clean_under_verify_and_the_raw_one_is_convicted() {
    let f = tower();
    let l = law(2.0);
    let raw = issue_path();
    let mut warns = Vec::new();
    convict_rapids_through_leave(&raw, &f, &l, 1e-6, &mut warns);
    assert_eq!(warns, vec![Warning::RapidInStock { at: 1 }, Warning::RapidInStock { at: 3 }]);
    let mut fixed = issue_path();
    feed_through_skin(&mut fixed, &f, &l, None, f64::NEG_INFINITY, 1200.0);
    let mut warns = Vec::new();
    convict_rapids_through_leave(&fixed, &f, &l, 1e-6, &mut warns);
    assert!(warns.is_empty(), "{warns:?}");
}

#[test]
fn no_skin_ahead_keeps_the_path_byte_for_byte() {
    assert!(LeaveLaw::of(25.0, 0.3, 0.3, 15.6).is_none());
    // A Top above the wall: the op cleared the skin itself.
    let f = tower();
    let Some(high) = LeaveLaw::of(25.0, 0.3, 0.0, 80.0) else { panic!("law") };
    let mut p = issue_path();
    assert_eq!(feed_through_skin(&mut p, &f, &high, None, 80.0, 1200.0), 0);
    assert_eq!(p, issue_path());
}
