//! Unit tests of the trochoidal slot's reach law (#8137): the cusp read on
//! the layout against the closed form, and both sides of the limit.
//!
//! Gate map: `camcraft_motion::machining2d::trochoid_reach`.

use super::super::trochoid_loops::{Chain, Layout, layout, layout_closed};
use super::{clears, permitted_cusp, wall_cusp};
use crate::geo2d::Point2;

const R: f64 = 5.0;

fn straight() -> Vec<Point2> {
    vec![Point2::new(0.0, 0.0), Point2::new(200.0, 0.0)]
}

fn lay(pts: &[Point2], b: f64, step: f64, fillet: f64, climb: bool) -> Layout {
    let ch = Chain::new(pts).expect("chain");
    layout(&ch, b, step, fillet, climb).expect("layout")
}

/// A half circle of radius `rad`, sampled finely.
fn half_circle(rad: f64) -> Vec<Point2> {
    (0..=720).map(|i| (f64::from(i) / 720.0 * std::f64::consts::PI).sin_cos()).map(|(s, c)| Point2::new(rad * c, rad * s)).collect()
}

#[test]
fn a_narrow_channel_leaves_the_cusp_of_two_discs() {
    // The loops are all but points: discs `S` apart along the wall.
    for step in [2.0, 5.0, 8.0] {
        let l = lay(&straight(), 0.01, step, 0.0, true);
        let want = (R * R + l.spacing * l.spacing / 4.0).sqrt() - R;
        let got = wall_cusp(&l, R);
        assert!((got - want).abs() < 0.02 * want, "{step}: {got} against {want}");
    }
    assert!((permitted_cusp(10.0) - (31.25f64.sqrt() - 5.0)).abs() < 1e-9);
}

#[test]
fn the_cusp_grows_with_the_step_and_reads_the_same_both_ways() {
    let mut last = 0.0;
    for step in [1.0, 2.0, 3.5, 5.0, 8.0, 10.0, 16.0] {
        let c = wall_cusp(&lay(&straight(), 3.0, step, 0.0, true), R);
        assert!(c > last, "{step}: {c} after {last}");
        for (fillet, climb) in [(1.0, true), (0.0, false), (1.0, false)] {
            let other = wall_cusp(&lay(&straight(), 3.0, step, fillet, climb), R);
            assert!((other - c).abs() < 1e-9, "{step}: {other} against {c}");
        }
        last = c;
    }
}

#[test]
fn the_outer_wall_of_a_curve_has_the_higher_cusp() {
    let flat = wall_cusp(&lay(&straight(), 3.0, 5.0, 0.0, true), R);
    for climb in [true, false] {
        let c = wall_cusp(&lay(&half_circle(30.0), 3.0, 5.0, 0.0, climb), R);
        // Climb around this circle ends the arcs on the inner wall, whose
        // points stand closer; the lead's wall is cut along a chord.
        assert!(if climb { c < flat } else { c > flat }, "climb {climb}: {c} against {flat}");
    }
}

#[test]
fn the_named_limit_is_accepted_and_a_step_past_it_is_not() {
    let pts = straight();
    let ch = Chain::new(&pts).expect("chain");
    let at = |s: f64| layout(&ch, 3.0, s, 1.0, true).map(|l| wall_cusp(&l, R));
    let try_step = |s: f64| clears(&layout(&ch, 3.0, s, 1.0, true).expect("layout"), s, 10.0, at);
    let why = try_step(10.0).expect_err("cusps").to_string();
    assert!(why.contains("forward step 10.000 mm") && why.contains("at most "), "{why}");
    let named: f64 = why.split("at most ").nth(1).and_then(|t| t.split(' ').next()).and_then(|t| t.parse().ok()).expect("a number");
    assert!((5.0..5.5).contains(&named), "{named}");
    assert!(try_step(named).is_ok());
    assert!(try_step(named + 0.2).is_err());
    // One tool radius is always permitted on a straight wall.
    for b in [0.1, 1.0, 3.0, 10.0, 40.0] {
        let l = layout(&ch, b, R, 0.0, true).expect("layout");
        assert!(wall_cusp(&l, R) <= permitted_cusp(10.0) + 1e-9, "band {b}");
    }
}

#[test]
fn degenerate_layouts_read_as_no_cusp() {
    let short = vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)];
    let l = lay(&short, 3.0, 20.0, 0.0, true);
    assert!(l.loops < 2 && wall_cusp(&l, R) == 0.0);
    let mut ring = half_circle(30.0);
    ring.extend(half_circle(30.0).into_iter().skip(1).map(|p| Point2::new(-p.x, -p.y)));
    ring.pop();
    ring.push(ring[0]);
    let ch = Chain::new_closed(&ring).expect("closed");
    assert!(layout_closed(&ch, 3.0, 2.0, 0.0, true).is_some_and(|l| wall_cusp(&l, R).is_finite()));
}
