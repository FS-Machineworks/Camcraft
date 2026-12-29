//! #9675, reviews 6548206019 and 6548507915 of #9707: sides of a window and marks whose pieces touch, and the
//! same answer at each angle. The plates are in `surround_corner`.
//! Provenance: hand-built sketches of our own; the random numbers are a linear congruence (textbook
//! material).

use super::common::*;
use super::surround::{cross, path, turned, unsure, with};
use super::surround_gate::all_held;
use super::surround_same::same;
use std::f64::consts::PI;

/// Drawings B and C: a window that ends near the rim of the plate, with sides that go on in line behind
/// an arm. Their outer ends stand on the rim, as the ends of a bend line do.
#[test]
fn an_island_in_a_window_with_arms_is_unsure() {
    let mut drawings = Vec::new();
    for gap in [0.0, 0.02, 2.0] {
        for arm in [35.0, 30.0] {
            let (a, b) = (arm - gap, 90.0 - arm + gap);
            let mut input = rect("plate", 0.0, 0.0, 90.0, 90.0);
            for at in [arm, 90.0 - arm] {
                input.extend([
                    line("window", 0.5, at, a, at),
                    line("window", b, at, 89.5, at),
                    line("window", at, 0.5, at, a),
                    line("window", at, b, at, 89.5),
                ]);
            }
            input.push(circle("island", 45.0, 45.0, 6.0));
            drawings.push((format!("plus, {gap}, {arm}"), input));
        }
        let tab = [
            line("window", 0.5, 20.0, 50.0 - gap, 20.0),
            line("window", 50.0, 20.0 + gap, 50.0, 40.0),
            line("window", 50.0, 40.0, 70.0, 40.0),
            line("window", 70.0, 40.0, 70.0, 20.0 + gap),
            line("window", 70.0 + gap, 20.0, 119.5, 20.0),
        ];
        let input = with(rect("plate", 0.0, 0.0, 120.0, 90.0), tab);
        let input = with(input, [circle("island", 20.0, 55.0, 6.0)]);
        drawings.push((format!("tab, {gap}"), input));
    }
    all_held("island", drawings);
}

/// The two lower corners of a window with arms: the free ends stand on one straight line with other ends,
/// where rounding decided at 92 of 360 angles. The answer is "not sure" at each angle.
#[test]
fn an_island_above_two_corners_of_a_window_reads_the_same_at_each_angle() {
    let corners = [
        path("window", &[(0.5, 30.0), (30.0, 30.0), (30.0, 0.5)]),
        path("window", &[(89.5, 30.0), (60.0, 30.0), (60.0, 0.5)]),
    ];
    let input = with(rect("plate", 0.0, 0.0, 90.0, 90.0), corners.concat());
    let input = with(input, [circle("island", 45.0, 45.0, 8.0)]);
    let sure: Vec<i32> = (0..360)
        .filter(|&k| unsure(&turned(&input, f64::from(k) * PI / 180.0)) != ["island"])
        .collect();
    assert!(sure.is_empty(), "{sure:?}");
}

/// The same plus, where the level sides go on past the corner and the other ones end on them; and one with
/// arms that are narrower than the gap of a corner.
#[test]
fn an_island_in_a_window_with_sides_that_go_on_is_unsure() {
    let plus = |[from, to]: [f64; 2], over: f64, gap: f64, island: f64| {
        let mut input = rect("plate", 0.0, 0.0, 90.0, 90.0);
        for at in [from, to] {
            input.extend([
                line("window", 0.5, at, from + over, at),
                line("window", to - over, at, 89.5, at),
                line("window", at, 0.5, at, from - gap),
                line("window", at, to + gap, at, 89.5),
            ]);
        }
        with(input, [circle("island", 45.0, 45.0, island)])
    };
    let mut drawings = Vec::new();
    for over in [4.0, 8.0] {
        for gap in [0.0, 0.02, 2.0, 2.9] {
            let input = plus([35.0, 55.0], over, gap, 6.0);
            drawings.push((format!("over {over}, {gap}"), input));
        }
    }
    for gap in [0.0, 0.02, 0.1] {
        let input = plus([43.8, 46.2], -gap, gap, 0.8);
        drawings.push((format!("narrow, {gap}"), input));
    }
    all_held("island", drawings);
}

/// A pocket along a side that goes on past the corner, where the next side ends on it: the side is no line
/// that is drawn again.
#[test]
fn a_pocket_on_a_side_that_goes_on_is_unsure() {
    let drawings = [0.0, 0.02, 2.0].map(|gap| {
        let sides = [
            line("outer", -6.0, 0.0, 100.0, 0.0),
            line("outer", 0.0, gap, 0.0, 60.0),
        ];
        let pocket = rect("pocket", 5.0, 0.0, 95.0, 40.0);
        (format!("gap {gap}"), with(sides.to_vec(), pocket))
    });
    all_held("pocket", drawings);
}

/// The lines of a small centre mark end within the gap of each other's body, and stay a mark.
#[test]
fn a_small_centre_mark_is_sure() {
    for half in [2.2, 2.5, 2.9, 3.5] {
        let hole = circle("hole", 20.0, 30.0, 1.5);
        let input = with(rect("plate", 0.0, 0.0, 120.0, 90.0), [hole]);
        same(
            &format!("{half}"),
            &with(input, cross(20.0, 30.0, half)),
            &[],
        );
    }
}

/// Two centre lines as dashes: they are sure when they cross in the middle of a gap or of a dash. When the
/// ends of the dashes meet at the crossing, they can be a corner.
#[test]
fn dashed_centre_lines_whose_dashes_meet_at_the_crossing_are_refused() {
    let part = |dashes: &[(f64, f64)]| {
        let lines = dashes.iter().flat_map(|&(a, b)| {
            [
                line("marks", a, 20.0, b, 20.0),
                line("marks", 20.0, a, 20.0, b),
            ]
        });
        with(rect("part", 0.0, 0.0, 40.0, 40.0), lines)
    };
    same("in a gap", &part(&[(-15.0, 19.0), (21.0, 55.0)]), &[]);
    let in_dash = [(-15.0, 10.0), (12.0, 28.0), (30.0, 55.0)];
    same("in a dash", &part(&in_dash), &[]);
    for from in [20.0, 19.98] {
        let dashes = [(-15.0, from), (22.5, 55.0)];
        same(&format!("at {from}"), &part(&dashes), &["part"]);
    }
}

/// Random drawings read the same at each angle: loose lines and arcs round circles and a triangle, and
/// parts with a centre mark near each other. The first reading alone changes its answer for some of them.
#[test]
fn a_random_drawing_reads_the_same_at_each_angle() {
    let mut state = 11u64;
    let mut next = |lo: f64, hi: f64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        lo + (hi - lo) * ((state >> 33) as f64 / (1u64 << 31) as f64)
    };
    let (mut held, mut all) = (0, 0);
    for number in 0..400 {
        let has_marks = number % 4 > 0;
        let mut input = Vec::new();
        for _ in 0..if has_marks { 0 } else { 1 + number % 3 } {
            let (x, y) = (next(0.0, 100.0), next(0.0, 80.0));
            input.push(if next(0.0, 3.0) < 1.0 {
                let (start, sweep) = (next(0.0, 6.0), next(0.5, 5.0));
                arc("open", x, y, next(5.0, 40.0), start, sweep)
            } else {
                line("open", x, y, next(0.0, 100.0), next(0.0, 80.0))
            });
        }
        for layer in ["a", "b", "c", "d"] {
            let (x, y) = (next(0.0, 70.0), next(0.0, 50.0));
            let size = next(3.0, 12.0);
            if layer == "d" {
                let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
                let at = corners.map(|(u, v)| (x + size * u, y + size * v));
                input.extend(path(layer, &at));
            } else {
                input.push(circle(layer, x, y, size));
            }
            if has_marks {
                input.extend(cross(x, y, size + next(1.0, 12.0)));
            }
            all += 1;
        }
        let says = unsure(&input);
        for k in 1..12 {
            let drawing = turned(&input, 0.53 * f64::from(k));
            assert_eq!(unsure(&drawing), says, "{number}, {k}: {input:?}");
        }
        held += says.len();
    }
    // The drawings are no proof when all of them read in one way.
    assert!(5 * held > all && 8 * held < 7 * all, "{held} of {all}");
}

/// Two parts with centre marks of one length. Within the gap, two ends are a corner and the marks have no
/// proof. Past the gap the first reading (`cover`) still refuses the parts, until the marks stand 10 mm
/// from each other.
#[test]
fn the_ends_of_two_centre_marks_make_a_corner_within_the_gap() {
    let parts = |gap: f64| {
        let (x, y) = (12.0 + gap, 12.0);
        let round = [circle("part", 0.0, 0.0, 5.0), circle("part", x, y, 5.0)];
        with(
            with(round.to_vec(), cross(0.0, 0.0, 12.0)),
            cross(x, y, 12.0),
        )
    };
    for gap in [0.02, 1.0, 2.99] {
        same(&format!("{gap}"), &parts(gap), &["part", "part"]);
    }
    // The first reading takes the halves of a split mark apart, so only the angle changes here.
    for gap in [3.01, 6.0] {
        for k in 0..24 {
            let drawing = turned(&parts(gap), 0.27 * f64::from(k));
            assert_eq!(unsure(&drawing), ["part", "part"], "{gap}, {k}");
        }
    }
    same("far", &parts(10.0), &[]);
}

/// The coordinator's decision on #9707: bend lines as dashes whose ends come within the gap of each
/// other are refused, and the user sets the side.
#[test]
fn dashed_bend_lines_with_ends_that_meet_are_refused() {
    let bends = |at: f64| {
        let dashes = (0..4).flat_map(|k| {
            let (a, b) = (30.0 * f64::from(k), 22.5 * f64::from(k));
            [
                line("bend", 20.0, b + 0.5, 20.0, b + 14.5),
                line("bend", 100.0, b + 0.5, 100.0, b + 14.5),
                line("bend", a + 0.5, at, a + 19.5, at),
                line("bend", a + 0.5, 90.0 - at, a + 19.5, 90.0 - at),
            ]
        });
        // The last dash of each line ends at the rim.
        let ends = [
            line("bend", 20.0, 84.0, 20.0, 89.5),
            line("bend", 100.0, 84.0, 100.0, 89.5),
            line("bend", 113.0, at, 119.5, at),
            line("bend", 113.0, 90.0 - at, 119.5, 90.0 - at),
        ];
        let plate = with(
            rect("plate", 0.0, 0.0, 120.0, 90.0),
            [circle("hole", 60.0, 45.0, 8.0)],
        );
        with(with(plate, dashes), ends)
    };
    same("dashed bends", &bends(12.0), &["hole"]);
}
