//! #5680: the skin law's geometry and its conviction, on the issue's tower.

use super::*;
use crate::cl::Move;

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

fn rapid(from: [f64; 3], to: [f64; 3]) -> Move {
    Move::new(MoveKind::Rapid, Point3::new(from[0], from[1], from[2]), Point3::new(to[0], to[1], to[2]), None)
}

#[test]
fn the_disc_reads_the_wall_it_reaches_and_not_the_one_it_misses() {
    let f = tower();
    // The issue's axis, 25.000 from the wall at X-30: a disc of 25.3 reaches it.
    assert_eq!(part_top_in_disc(&f, -55.0, 0.0, 25.3), Some(75.0));
    // 25.4 from the wall: only the base.
    assert_eq!(part_top_in_disc(&f, -55.4, 0.0, 25.3), Some(15.0));
    // Off the part entirely.
    assert_eq!(part_top_in_disc(&f, -200.0, 0.0, 25.3), None);
}

#[test]
fn a_sloped_facet_peaks_up_its_slope_on_the_circle() {
    // z = x over a large facet: the disc about (0, 0) of radius 2 peaks at x = 2.
    let f = [tri([-50.0, -50.0, -50.0], [50.0, -50.0, 50.0], [0.0, 50.0, 0.0])];
    let top = part_top_in_disc(&f, 0.0, 0.0, 2.0).unwrap_or(f64::NAN);
    assert!((top - 2.0).abs() < 1e-9, "{top}");
}

#[test]
fn the_law_stands_only_when_a_thicker_skin_is_ahead() {
    assert!(LeaveLaw::of(25.0, 0.3, 0.0, 15.6).is_some());
    assert!(LeaveLaw::of(25.0, 0.3, 0.3, 15.6).is_none());
    assert!(LeaveLaw::of(25.0, 0.0, 0.0, 15.6).is_none());
    assert!(LeaveLaw::of(f64::NAN, 0.3, 0.0, 15.6).is_none());
}

#[test]
fn the_issue_lift_runs_through_the_skin_and_one_above_it_does_not() {
    let f = tower();
    let Some(law) = LeaveLaw::of(25.0, 0.3, 0.0, 15.6) else { panic!("law") };
    assert_eq!(law.skin_top(&f, -55.0, 0.0, 15.001, 100.0), Some(75.3));
    assert_eq!(law.skin_top(&f, -54.995, 0.0, 15.001, 100.0), Some(75.3));
    assert_eq!(law.skin_top(&f, -55.0, 0.0, 76.3, 100.0), None);
    // Beside the wall, but with no skin: the op keeps the leave ahead.
    assert_eq!(law.skin_top(&f, -55.31, 0.0, 15.001, 100.0), None);
    // Out in the open the base is below the op's Top.
    assert_eq!(law.skin_top(&f, -100.0, 0.0, 15.001, 100.0), None);
}

#[test]
fn verify_convicts_the_rapid_through_the_skin_by_name() {
    let f = tower();
    let Some(law) = LeaveLaw::of(25.0, 2.0, 0.0, 15.6) else { panic!("law") };
    let mut path = Toolpath::default();
    path.moves.push(rapid([-55.0, 0.0, 15.001], [-55.0, 0.0, 100.0]));
    path.moves.push(rapid([-55.0, 0.0, 100.0], [-150.0, 0.0, 100.0]));
    path.moves.push(rapid([-150.0, 0.0, 100.0], [-150.0, 0.0, 15.001]));
    path.moves.push(Move::new(MoveKind::Feed, Point3::new(-56.0, 0.0, 15.001), Point3::new(-56.0, 0.0, 78.0), Some(1200.0)));
    path.moves.push(rapid([-56.0, 0.0, 78.0], [-56.0, 0.0, 100.0]));
    path.moves.push(rapid([-56.0, 0.0, 100.0], [-56.0, 0.0, 20.0]));
    let mut warns = vec![Warning::RapidInStock { at: 0 }];
    convict_rapids_through_leave(&path, &f, &law, 1e-6, &mut warns);
    assert_eq!(warns, vec![Warning::RapidInStock { at: 0 }, Warning::RapidInStock { at: 5 }]);
}
