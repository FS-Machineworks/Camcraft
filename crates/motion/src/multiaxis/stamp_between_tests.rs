//! Unit laws of the swept flank proof (`stamp_between`, #6232).
//! Provenance: our own fixtures; no vendor material consulted.

use super::*;
use crate::multiaxis::stamp_link::flank_clear;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

fn boxed(f: &[Triangle]) -> (Vec<[f64; 6]>, [f64; 6]) {
    let boxes: Vec<[f64; 6]> = f
        .iter()
        .map(|t| {
            let (a, b, c) = (t.a, t.b, t.c);
            [a.x.min(b.x).min(c.x), a.y.min(b.y).min(c.y), a.z.min(b.z).min(c.z),
             a.x.max(b.x).max(c.x), a.y.max(b.y).max(c.y), a.z.max(b.z).max(c.z)]
        })
        .collect();
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for b in &boxes {
        for i in 0..3 {
            bounds[i] = bounds[i].min(b[i]);
            bounds[i + 3] = bounds[i + 3].max(b[i + 3]);
        }
    }
    (boxes, bounds)
}

const R: f64 = 3.0;
const TOL: f64 = 0.05;

fn sweep(m: Motion, f: &[Triangle]) -> Sweep {
    let (boxes, bounds) = boxed(f);
    sweep_proved(m, R, TOL, f, &boxes, &bounds)
}

fn ends_clear(m: Motion, f: &[Triangle]) -> bool {
    let (boxes, bounds) = boxed(f);
    let c0 = add(m.tip0, m.a0, R);
    let c1 = add(m.tip1, m.a1, R);
    flank_clear(c0, m.a0, R, TOL, f, &boxes, &bounds) && flank_clear(c1, m.a1, R, TOL, f, &boxes, &bounds)
}

/// A spike whose tip stands at `(0, y, 5)`, pointing toward +Y from
/// far behind it, so only the middle of a move along X meets it.
fn spike(y: f64) -> Triangle {
    Triangle::new(p(0.0, y, 5.0), p(-0.2, y - 6.0, 5.0), p(0.2, y - 6.0, 5.0))
}

#[test]
fn a_spike_between_two_clear_ends_of_a_level_move_is_in() {
    // An upright column at y 0 runs from x -6 to x 6; the spike tip
    // stands 2.9 off its line at x 0, and each end stands 6 away.
    let up = [0.0, 0.0, 1.0];
    let m = Motion { tip0: p(-6.0, 0.0, 0.0), a0: up, tip1: p(6.0, 0.0, 0.0), a1: up };
    let f = [spike(-2.9)];
    assert!(ends_clear(m, &f), "both ends are proved clear");
    match sweep(m, &f) {
        Sweep::In { depth, t } => {
            assert!((depth - 0.05).abs() < 1e-3, "depth past the tolerance {depth}");
            assert!((t - 0.5).abs() < 0.05, "the middle of the move, got t {t}");
        }
        other => panic!("the spike between the ends is in the sweep, got {other:?}"),
    }
    // A spike 3.0 off the line holds the floor everywhere.
    assert_eq!(sweep(m, &[spike(-3.0)]), Sweep::Clear);
}

#[test]
fn a_turn_whose_middle_pose_leans_into_a_wall_is_in() {
    // The tip stands still; the axis turns 60 deg about Y, from 30 deg
    // off +Z toward -X to 30 deg toward +X. A plate at z 9.5 stands over
    // the upright column only: the end columns pass beside its edges
    // (x = +-2.5) and are clear, the upright middle meets it.
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let m = Motion { tip0: p(0.0, 0.0, 0.0), a0: [-s, 0.0, c], tip1: p(0.0, 0.0, 0.0), a1: [s, 0.0, c] };
    let plate = [
        Triangle::new(p(-0.5, -5.0, 9.5), p(0.5, -5.0, 9.5), p(0.5, 5.0, 9.5)),
        Triangle::new(p(-0.5, -5.0, 9.5), p(0.5, 5.0, 9.5), p(-0.5, 5.0, 9.5)),
    ];
    assert!(ends_clear(m, &plate), "both end columns pass beside the plate");
    assert!(matches!(sweep(m, &plate), Sweep::In { .. }), "{:?}", sweep(m, &plate));
}

#[test]
fn a_move_far_from_the_part_is_clear_and_cheap() {
    let up = [0.0, 0.0, 1.0];
    let lean = [0.6, 0.0, 0.8];
    let m = Motion { tip0: p(-6.0, 40.0, 0.0), a0: up, tip1: p(6.0, 40.0, 0.0), a1: lean };
    assert_eq!(sweep(m, &[spike(-2.9)]), Sweep::Clear);
}

#[test]
fn a_bad_axis_or_a_half_turn_is_not_proved() {
    let f = [spike(-2.9)];
    let up = [0.0, 0.0, 1.0];
    for a in [[0.0, 0.0, 2.0], [f64::NAN, 0.0, 1.0], [0.0, 0.0, -1.0]] {
        let m = Motion { tip0: p(0.0, 40.0, 0.0), a0: up, tip1: p(1.0, 40.0, 0.0), a1: a };
        assert_eq!(sweep(m, &f), Sweep::Unproved, "{a:?}");
    }
}
