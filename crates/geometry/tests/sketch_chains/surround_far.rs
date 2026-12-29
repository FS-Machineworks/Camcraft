//! #9675: broken outlines with wide open corners, with one side lost, and with a circle on a side;
//! and the good parts that look like them.
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{cross, path, turned, unsure, with};
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;

const NONE: [&str; 0] = [];

/// The input, and the same input turned and moved.
fn reads(input: &[LayeredPrimitive], says: &[&str], tag: &str) {
    assert_eq!(unsure(input), says, "{tag}");
    assert_eq!(unsure(&turned(input, 0.4)), says, "{tag}, turned");
}

/// Four sides from (`x`, `y`) of `w` by `h`, which stop `gap` before each corner.
fn sides(layer: &str, [x, y, w, h]: [f64; 4], gap: f64) -> Vec<LayeredPrimitive> {
    let (u, v) = (x + w, y + h);
    vec![
        line(layer, x + gap, y, u - gap, y),
        line(layer, u, y + gap, u, v - gap),
        line(layer, u - gap, v, x + gap, v),
        line(layer, x, v - gap, x, y + gap),
    ]
}

/// Drawing 1: a window with open corners in a good plate, and an island in it.
#[test]
fn an_island_in_a_window_with_open_corners_is_unsure() {
    let window = [20.0, 20.0, 80.0, 50.0];
    for gap in [0.4, 0.8, 2.0, 3.0, 5.0, 8.0] {
        for (x, y) in [(60.0, 45.0), (40.0, 40.0), (85.0, 45.0)] {
            let mut input = rect("plate", 0.0, 0.0, 120.0, 90.0);
            input.extend(sides("window", window, gap));
            input.push(circle("island", x, y, 10.0));
            // The plate has a hole beside the window: it stays sure.
            input.push(circle("hole", 110.0, 80.0, 4.0));
            reads(&input, &["island"], &format!("gap {gap} at {x},{y}"));
        }
    }
}

/// Relief circles at the corners, on which the sides end, are no rim of the plate.
#[test]
fn a_window_whose_sides_end_on_relief_circles_is_unsure() {
    let mut input = rect("plate", 0.0, 0.0, 120.0, 90.0);
    input.extend(sides("window", [20.0, 20.0, 80.0, 50.0], 3.0));
    for (x, y) in [(20.0, 20.0), (100.0, 20.0), (100.0, 70.0), (20.0, 70.0)] {
        input.push(circle("relief", x, y, 3.0));
    }
    input.push(circle("island", 60.0, 45.0, 10.0));
    assert!(unsure(&input).contains(&"island".to_owned()));
}

/// A circle on the middle of a side of the window takes the side not away.
#[test]
fn a_window_with_open_corners_and_circles_on_its_sides_is_unsure() {
    let mut input = rect("plate", 0.0, 0.0, 120.0, 90.0);
    input.extend(sides("window", [20.0, 20.0, 80.0, 50.0], 5.0));
    input.push(circle("side", 60.0, 20.0, 6.0));
    input.push(circle("side", 60.0, 70.0, 6.0));
    input.push(circle("island", 60.0, 45.0, 10.0));
    assert!(unsure(&input).contains(&"island".to_owned()));
}

/// Drawing 2: two sides from one corner are no centre mark.
#[test]
fn an_island_in_a_window_that_lost_one_side_is_unsure() {
    let mut input = rect("plate", 0.0, 0.0, 120.0, 90.0);
    input.push(line("window", 10.0, 10.0, 110.0, 10.0));
    input.push(line("window", 10.0, 10.0, 60.0, 80.0));
    input.push(circle("island", 50.0, 32.0, 8.0));
    reads(&input, &["island"], "two sides");
    // A short stub behind the corner makes no mark of them.
    input.push(line("window", 10.0, 10.0, 5.0, 3.0));
    input.push(line("window", 10.0, 10.0, 3.0, 10.0));
    reads(&input, &["island"], "two sides with stubs");
}

/// Drawing 3: four sides without their fillets of radius `r`, and a hole in the middle.
fn no_fillets(r: f64) -> Vec<LayeredPrimitive> {
    with(
        sides("outer", [0.0, 0.0, 100.0, 60.0], r),
        [circle("hole", 50.0, 30.0, 8.0)],
    )
}

#[test]
fn a_hole_in_an_outline_without_its_fillets_is_unsure_with_circles_on_the_sides() {
    let own = |x: f64, y: f64| with(vec![circle("side", x, y, 6.0)], cross(x, y, 8.0));
    for r in [5.0, 10.0, 16.0, 20.0] {
        reads(&no_fillets(r), &["hole"], &format!("r{r}"));
        let one = with(no_fillets(r), [circle("side", 50.0, 0.0, 6.0)]);
        let two = with(one.clone(), [circle("side", 50.0, 60.0, 6.0)]);
        let ends = with(
            no_fillets(r),
            [
                circle("side", 0.0, 30.0, 6.0),
                circle("side", 100.0, 30.0, 6.0),
            ],
        );
        let marked = with(with(no_fillets(r), own(50.0, 0.0)), own(50.0, 60.0));
        for (tag, input) in [
            ("one", one),
            ("two", two),
            ("ends", ends),
            ("marked", marked),
        ] {
            assert!(unsure(&input).contains(&"hole".to_owned()), "r{r}, {tag}");
        }
    }
}

/// The base of a box with a corner relief: its four bend lines stand as the sides of a window.
#[test]
fn the_bend_lines_of_a_good_sheet_make_no_window() {
    let blank = path(
        "blank",
        &[
            (20.0, 0.0),
            (100.0, 0.0),
            (100.0, 17.0),
            (103.0, 20.0),
            (120.0, 20.0),
            (120.0, 70.0),
            (103.0, 70.0),
            (100.0, 73.0),
            (100.0, 90.0),
            (20.0, 90.0),
            (20.0, 73.0),
            (17.0, 70.0),
            (0.0, 70.0),
            (0.0, 20.0),
            (17.0, 20.0),
            (20.0, 17.0),
            (20.0, 0.0),
        ],
    );
    // Each bend ends on the relief, or `short` before it.
    for short in [0.0, 0.5] {
        let (x, y) = (100.0 - short, 70.0 - short);
        let bends = [
            line("bend", 20.0 + short, 17.0, x, 17.0),
            line("bend", 20.0 + short, 73.0, x, 73.0),
            line("bend", 17.0, 20.0 + short, 17.0, y),
            line("bend", 103.0, 20.0 + short, 103.0, y),
        ];
        let input = with(
            with(blank.clone(), bends),
            [
                circle("hole", 60.0, 45.0, 6.0),
                circle("hole", 30.0, 30.0, 3.0),
            ],
        );
        reads(&input, &NONE, &format!("short {short}"));
    }
}

/// The holes of a bolt circle with their centre marks stand round the bore of a good flange.
#[test]
fn a_bore_in_a_ring_of_marked_holes_is_sure() {
    for (count, half) in [(6, 6.5), (12, 6.5), (12, 7.5), (16, 6.0)] {
        let mut input = vec![
            circle("flange", 0.0, 0.0, 60.0),
            circle("bore", 0.0, 0.0, 20.0),
        ];
        for k in 0..count {
            let angle = f64::from(k) * std::f64::consts::TAU / f64::from(count);
            let (x, y) = (42.0 * angle.cos(), 42.0 * angle.sin());
            input.push(circle("bolt", x, y, 5.0));
            input.extend(cross(x, y, half));
        }
        reads(&input, &NONE, &format!("{count} holes, marks of {half}"));
    }
}

/// Slots side by side, each with one centre line that ends 3 mm past its ends. The first reading (`cover`)
/// refuses each slot between two others, and nothing that it refuses gets a side.
#[test]
fn a_slot_between_slots_with_one_centre_line_each_is_refused() {
    let mut input = Vec::new();
    for i in 0..5 {
        let y = f64::from(i) * 20.0;
        input.extend(rect("slot", 0.0, y, 80.0, y + 10.0));
        input.push(line("marks", -3.0, y + 5.0, 83.0, y + 5.0));
    }
    reads(&input, &["slot"; 3], "slots");
    // Farther from each other, their centre lines cover less.
    let mut input = Vec::new();
    for i in 0..5 {
        let y = f64::from(i) * 120.0;
        input.extend(rect("slot", 0.0, y, 80.0, y + 10.0));
        input.push(line("marks", -3.0, y + 5.0, 83.0, y + 5.0));
    }
    reads(&input, &NONE, "slots far from each other");
}

/// The marks of a part that is not square are equally long past it, or equally long in all.
#[test]
fn parts_with_marks_of_two_lengths_are_sure() {
    for (h, v) in [(56.0, 31.0), (60.0, 60.0)] {
        let mut input = Vec::new();
        for i in 0..3 {
            for j in 0..3 {
                let (x, y) = (f64::from(i) * 130.0, f64::from(j) * 130.0);
                input.extend(rect("part", x - 50.0, y - 25.0, x + 50.0, y + 25.0));
                input.push(line("marks", x - h, y, x + h, y));
                input.push(line("marks", x, y - v, x, y + v));
            }
        }
        reads(&input, &NONE, &format!("{h} and {v}"));
    }
}
