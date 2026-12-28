//! #9642: broken outlines that lost a whole piece, so that the pieces left cover half of the
//! directions or less; and the good parts that look like them.
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{path, turned, unsure, with};
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;
use std::f64::consts::PI;

const NONE: [&str; 0] = [];

/// The input, and the same input turned and moved.
fn reads(input: &[LayeredPrimitive], says: &[&str], tag: &str) {
    for angle in [0.4, 1.9, 3.3] {
        assert_eq!(unsure(&turned(input, angle)), says, "{tag}, turned {angle}");
    }
    assert_eq!(unsure(input), says, "{tag}");
}

/// Drawing 1: a round plate of two half arcs that lost the upper one.
#[test]
fn a_hole_in_the_lost_half_of_a_round_plate_is_unsure() {
    for (x, y) in [(0.0, 20.0), (0.0, 40.0), (30.0, 20.0), (0.0, -20.0)] {
        let input = [
            arc("outer", 0.0, 0.0, 50.0, PI, PI),
            circle("holes", x, y, 5.0),
        ];
        reads(&input, &["holes"], &format!("{x},{y}"));
    }
    // A quarter or three quarters are left, in one piece or in two.
    for (start, sweep) in [(0.0, 0.5 * PI), (0.0, 1.5 * PI), (1.0, 1.2 * PI)] {
        let hole = circle("holes", 25.0, -25.0, 5.0);
        let one = [arc("outer", 0.0, 0.0, 50.0, start, sweep), hole.clone()];
        reads(&one, &["holes"], &format!("arc of {sweep}"));
        let two = [
            arc("outer", 0.0, 0.0, 50.0, start, 0.5 * sweep),
            arc("outer", 0.0, 0.0, 50.0, start + 0.5 * sweep, 0.5 * sweep),
            hole,
        ];
        reads(&two, &["holes"], &format!("two arcs of {sweep}"));
    }
}

/// Drawing 2: a rectangle that lost two sides, also with an open corner between the other two.
#[test]
fn a_hole_beside_two_sides_of_a_rectangle_is_unsure() {
    for gap in [0.0, 0.5, 4.0] {
        let sides = [
            line("outer", gap, 0.0, 100.0, 0.0),
            line("outer", 0.0, gap, 0.0, 60.0),
        ];
        for (x, y) in [(50.0, 30.0), (20.0, 20.0), (85.0, 45.0)] {
            let input = with(sides.to_vec(), [circle("hole", x, y, 6.0)]);
            reads(&input, &["hole"], &format!("gap {gap} at {x},{y}"));
        }
    }
}

/// A plate cut across the middle, and a plate that lost one corner.
#[test]
fn a_hole_in_the_lost_half_or_the_lost_corner_of_a_plate_is_unsure() {
    let half = path(
        "outer",
        &[(50.0, 0.0), (0.0, 0.0), (0.0, 40.0), (50.0, 40.0)],
    );
    let input = with(half, [circle("hole", 80.0, 20.0, 6.0)]);
    reads(&input, &["hole"], "half");
    let corner = path(
        "outer",
        &[
            (100.0, 30.0),
            (100.0, 0.0),
            (0.0, 0.0),
            (0.0, 80.0),
            (40.0, 80.0),
        ],
    );
    let input = with(corner, [circle("hole", 88.0, 68.0, 6.0)]);
    reads(&input, &["hole"], "corner");
}

/// Inside a good plate: a window that lost half of itself, and the island in it.
#[test]
fn an_island_in_a_window_that_lost_its_half_is_unsure() {
    let input = with(
        rect("plate", 0.0, 0.0, 120.0, 90.0),
        [
            line("window", 20.0, 20.0, 80.0, 20.0),
            line("window", 20.0, 20.0, 20.0, 70.0),
            circle("island", 60.0, 50.0, 8.0),
            circle("hole", 105.0, 75.0, 5.0),
        ],
    );
    reads(&input, &["island"], "window");
}

/// The lost half stands round a good loop with a hole in it: neither of the two is sure.
#[test]
fn a_loop_in_a_half_outline_takes_its_hole_with_it() {
    let input = [
        arc("outer", 0.0, 0.0, 80.0, PI, PI),
        circle("ring", 0.0, 30.0, 20.0),
        circle("island", 0.0, 30.0, 8.0),
    ];
    reads(&input, &["island", "ring"], "ring");
}

/// Dimensions stand on a part and go round nothing: their two extension lines start at its rim.
#[test]
fn a_part_with_dimensions_is_sure() {
    let part = with(
        rect("part", 0.0, 0.0, 100.0, 80.0),
        [
            circle("hole", 50.0, 72.0, 4.0),
            circle("hole", 8.0, 40.0, 4.0),
        ],
    );
    for start in [80.0, 81.0] {
        let above = path(
            "d",
            &[(0.0, start), (0.0, 95.0), (100.0, 95.0), (100.0, start)],
        );
        reads(&with(part.clone(), above), &NONE, &format!("from {start}"));
    }
    // The extension lines go on past the dimension line.
    let over = [
        line("d", 0.0, 81.0, 0.0, 95.0),
        line("d", 0.0, 95.0, 0.0, 97.0),
        line("d", 0.0, 95.0, 100.0, 95.0),
        line("d", 100.0, 81.0, 100.0, 95.0),
        line("d", 100.0, 95.0, 100.0, 97.0),
    ];
    reads(&with(part, over), &NONE, "over");
}

/// Two sides of the outline that are drawn a second time make no larger outline.
#[test]
fn a_part_with_two_sides_drawn_again_is_sure() {
    let input = with(
        rect("part", 0.0, 0.0, 100.0, 80.0),
        [
            line("again", 0.0, 0.0, 100.0, 0.0),
            line("again", 0.0, 0.0, 0.0, 80.0),
        ],
    );
    reads(&input, &NONE, "again");
}

/// A line that is drawn in one part goes round no other part.
#[test]
fn an_engraving_in_a_part_is_round_no_part_beside_it() {
    // The part is an L, and a small part stands in its notch.
    let part = path(
        "part",
        &[
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0, 20.0),
            (20.0, 20.0),
            (20.0, 100.0),
            (0.0, 100.0),
            (0.0, 0.0),
        ],
    );
    let engraving = path("text", &[(95.0, 10.0), (10.0, 10.0), (10.0, 95.0)]);
    let input = with(
        with(part, engraving),
        [circle("beside", 50.0, 50.0, 10.0)],
    );
    reads(&input, &NONE, "engraving");
}

/// A part beside a half outline, and one that reaches over the line of its lost half.
#[test]
fn a_part_that_is_not_inside_the_lost_half_is_sure() {
    for (x, r) in [(80.0, 10.0), (45.0, 10.0)] {
        let input = [
            arc("outer", 0.0, 0.0, 50.0, PI, PI),
            circle("part", x, 5.0, r),
        ];
        reads(&input, &NONE, &format!("{x}"));
    }
}
