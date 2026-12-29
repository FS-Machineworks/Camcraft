//! #9675, #9642: the answer does not depend on how a drawing is made. Each drawing of the two
//! issues, of the review of #9707 and of its pre-read is read as it is, mirrored, turned, with the
//! order and the directions reversed, and with each side split in two (`surround_forms`).
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{cross, path, unsure, with};
use super::surround_forms::forms;
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;
use std::f64::consts::PI;

/// Each form of `input` has the unsure chains `says`.
pub(super) fn same(tag: &str, input: &[LayeredPrimitive], says: &[&str]) {
    for (form, drawing) in forms(input) {
        assert_eq!(unsure(&drawing), says, "{tag}, {form}");
    }
}

/// Each form of `input` has `layer` among its unsure chains, and all forms say the same.
pub(super) fn same_with(tag: &str, input: &[LayeredPrimitive], layer: &str) {
    let says = unsure(input);
    assert!(says.iter().any(|l| l == layer), "{tag}: {says:?}");
    let says: Vec<&str> = says.iter().map(String::as_str).collect();
    same(tag, input, &says);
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

/// The closed plate of 120 x 90.
pub(super) fn plate(more: Vec<LayeredPrimitive>) -> Vec<LayeredPrimitive> {
    with(rect("plate", 0.0, 0.0, 120.0, 90.0), more)
}

const WINDOW: [f64; 4] = [20.0, 20.0, 80.0, 50.0];

/// Drawing 1 of #9675 and blocker 1 of the review: the gap is no proof.
#[test]
fn an_island_in_a_window_is_unsure_however_wide_the_corners_are_open() {
    for gap in [0.4, 0.8, 2.0, 5.0, 8.0, 11.0, 12.0, 16.0, 20.0, 24.0] {
        let input = with(
            plate(sides("window", WINDOW, gap)),
            [
                circle("island", 60.0, 45.0, 10.0),
                circle("hole", 110.0, 80.0, 4.0),
            ],
        );
        same(&format!("gap {gap}"), &input, &["island"]);
    }
    for gap in [20.0, 25.0, 35.0] {
        let input = with(
            rect("plate", 0.0, 0.0, 120.0, 120.0),
            with(
                sides("window", [20.0, 20.0, 80.0, 80.0], gap),
                [circle("island", 60.0, 60.0, 10.0)],
            ),
        );
        same(&format!("square, gap {gap}"), &input, &["island"]);
    }
}

/// Drawing 2 of #9675, and what is left of a window when one side or two are lost.
#[test]
fn an_island_in_a_window_that_lost_sides_is_unsure() {
    let triangle = [
        line("window", 10.0, 10.0, 110.0, 10.0),
        line("window", 10.0, 10.0, 60.0, 80.0),
        circle("island", 50.0, 32.0, 8.0),
    ];
    same("triangle", &plate(triangle.to_vec()), &["island"]);
    let all = sides("window", WINDOW, 3.0);
    let island = circle("island", 60.0, 45.0, 10.0);
    for (tag, left) in [
        ("three", vec![0, 1, 2]),
        ("corner", vec![0, 1]),
        ("facing", vec![0, 2]),
        ("ends", vec![1, 3]),
    ] {
        let left = left.into_iter().map(|i: usize| all[i].clone()).collect();
        same(tag, &with(plate(left), [island.clone()]), &["island"]);
    }
}

/// Drawing 3 of #9675 and blocker 2: circles on the sides, with the centre lines of the plate and
/// with marks that go far past the circles.
#[test]
fn a_hole_in_a_plate_without_fillets_is_unsure_with_any_mark_on_its_sides() {
    let hole = circle("hole", 50.0, 30.0, 8.0);
    let on = |x: f64, y: f64| circle("side", x, y, 6.0);
    let mark = |x: f64, a: f64, b: f64| line("marks", x, a, x, b);
    let extra: [(&str, Vec<LayeredPrimitive>); 9] = [
        ("none", vec![]),
        ("one", vec![on(50.0, 0.0)]),
        ("two", vec![on(50.0, 0.0), on(50.0, 60.0)]),
        ("line", vec![on(50.0, 0.0), mark(50.0, -10.0, 70.0)]),
        (
            "two and line",
            vec![on(50.0, 0.0), on(50.0, 60.0), mark(50.0, -10.0, 70.0)],
        ),
        (
            "two and long line",
            vec![on(50.0, 0.0), on(50.0, 60.0), mark(50.0, -15.0, 75.0)],
        ),
        (
            "ticks",
            vec![
                on(50.0, 0.0),
                on(50.0, 60.0),
                mark(50.0, -18.0, 18.0),
                mark(50.0, 42.0, 78.0),
            ],
        ),
        ("mark of 20", vec![on(50.0, 0.0), mark(50.0, -20.0, 20.0)]),
        (
            "own marks",
            with(vec![on(50.0, 0.0)], cross(50.0, 0.0, 8.0)),
        ),
    ];
    for r in [5.0, 10.0, 16.0, 20.0, 25.0] {
        for (tag, more) in &extra {
            let input = with(
                with(sides("outer", [0.0, 0.0, 100.0, 60.0], r), more.clone()),
                [hole.clone()],
            );
            same_with(&format!("r{r}, {tag}"), &input, "hole");
        }
    }
}

/// Blocker 3: two halves of one side are one side.
#[test]
fn an_island_in_a_window_with_sides_in_two_pieces_is_unsure() {
    for gap in [0.8, 3.0, 8.0] {
        let [x, y, w, h] = WINDOW;
        let (u, v, m) = (x + w, y + h, x + 0.5 * w);
        let window = vec![
            line("window", x + gap, y, m, y),
            line("window", m, y, u - gap, y),
            line("window", x + gap, v, m, v),
            line("window", m, v, u - gap, v),
            line("window", x, y + gap, x, v - gap),
            line("window", u, y + gap, u, v - gap),
        ];
        let input = with(plate(window), [circle("island", 60.0, 45.0, 10.0)]);
        same(&format!("gap {gap}"), &input, &["island"]);
    }
}

/// Blocker 4: what stands in an unsure loop is unsure, however deep it is.
#[test]
fn all_that_is_in_an_unsure_loop_is_unsure() {
    for r in [10.0, 12.0, 14.0, 16.0, 20.0] {
        let input = with(
            sides("outer", [0.0, 0.0, 100.0, 60.0], r),
            with(
                rect("window", 20.0, 15.0, 80.0, 45.0),
                [
                    circle("island", 50.0, 30.0, 6.0),
                    circle("bore", 50.0, 30.0, 2.0),
                ],
            ),
        );
        same(&format!("r{r}"), &input, &["bore", "island", "window"]);
    }
}

/// Blocker 5: a side along the rim of the plate is no bend line, and a line whose two ends stand on
/// two rings is none.
#[test]
fn a_side_of_a_window_near_the_rim_is_no_bend_line() {
    for web in [0.1, 0.5, 0.8, 1.0, 1.2] {
        let input = with(
            rect("plate", 0.0, 0.0, 120.0, 50.0 + 2.0 * web),
            with(
                sides("window", [20.0, web, 80.0, 50.0], 3.0),
                [circle("island", 60.0, 25.0 + web, 10.0)],
            ),
        );
        same(&format!("web {web}"), &input, &["island"]);
    }
    let relief = plate(vec![
        line("window", 0.8, 20.0, 77.0, 20.0),
        line("window", 0.8, 70.0, 77.0, 70.0),
        line("window", 0.5, 23.0, 0.5, 67.0),
        line("window", 80.0, 23.0, 80.0, 67.0),
        circle("relief", 80.0, 20.0, 3.0),
        circle("relief", 80.0, 70.0, 3.0),
        circle("island", 40.0, 45.0, 10.0),
    ]);
    same_with("relief", &relief, "island");
}

/// Blocker 6: a half window on each rim of the plate.
#[test]
fn an_island_in_a_half_window_on_the_rim_is_unsure() {
    let right = path("window", &[(120.0, 20.0), (60.0, 20.0), (60.0, 70.0)]);
    let input = with(plate(right), [circle("island", 90.0, 45.0, 8.0)]);
    same("side", &input, &["island"]);
    let top = path("window", &[(20.0, 90.0), (20.0, 40.0), (80.0, 40.0)]);
    let input = with(plate(top), [circle("island", 50.0, 65.0, 8.0)]);
    same("top", &input, &["island"]);
    let arc = arc("window", 90.0, 45.0, 30.0, PI, PI);
    let input = with(plate(vec![arc]), [circle("island", 90.0, 58.0, 6.0)]);
    same("arc", &input, &["island"]);
}

/// The two drawings of #9642, and outlines of which less is left.
#[test]
fn a_hole_in_an_outline_that_lost_a_piece_is_unsure() {
    let hole = |x: f64, y: f64| circle("hole", x, y, 5.0);
    let half = arc("outer", 0.0, 0.0, 50.0, PI, PI);
    same("half arc", &[half.clone(), hole(0.0, 20.0)], &["hole"]);
    // The half arc can be the end of a slot too.
    same("end of a slot", &[half, hole(0.0, 90.0)], &["hole"]);
    let corner = [
        line("outer", 0.0, 0.0, 100.0, 0.0),
        line("outer", 0.0, 0.0, 0.0, 60.0),
        hole(50.0, 30.0),
    ];
    same("two sides", &corner, &["hole"]);
    let side = path("outer", &[(0.0, 3.0), (0.0, 0.0), (100.0, 0.0)]);
    let input = with(side, [hole(90.0, 200.0)]);
    same("one side and a bit", &input, &["hole"]);
    let fillet = [arc("outer", 0.0, 0.0, 10.0, PI, 0.5 * PI), hole(80.0, 40.0)];
    same("one fillet", &fillet, &["hole"]);
    let strip = path("outer", &[(0.0, 70.0), (0.0, 80.0), (100.0, 80.0)]);
    same("a small rest", &with(strip, [hole(50.0, 10.0)]), &["hole"]);
}

/// One side and a bit of the next one are left, and the side looks like a mark. No proof covers it.
#[test]
fn one_side_that_looks_like_a_mark_is_a_side() {
    let island = |y: f64| circle("island", 60.0, y, 8.0);
    // Along the rim, a bend line has both ends near it too.
    let rim = with(
        plate(vec![
            line("window", 20.0, 0.5, 100.0, 0.5),
            line("window", 100.0, 3.5, 100.0, 10.0),
        ]),
        [island(45.0)],
    );
    same("along the rim", &rim, &["island"]);
    // One end on the rim of the plate, and one on the rim of a relief circle.
    let relief = plate(vec![
        line("window", 0.8, 20.0, 77.0, 20.0),
        line("window", 80.0, 23.0, 80.0, 28.0),
        circle("relief", 80.0, 20.0, 3.0),
        island(45.0),
    ]);
    same_with("two rings", &relief, "island");
    // A circle in the middle of the side, alone and with a mark that is shorter than the side.
    let side = |more: Vec<LayeredPrimitive>| {
        let input = vec![
            line("outer", 16.0, 0.0, 84.0, 0.0),
            line("outer", 0.0, 16.0, 0.0, 20.0),
            circle("side", 50.0, 0.0, 6.0),
            circle("hole", 50.0, 30.0, 8.0),
        ];
        with(input, more)
    };
    same_with("circle", &side(vec![]), "hole");
    let mark = line("marks", 50.0, -20.0, 50.0, 20.0);
    same_with("circle with a mark", &side(vec![mark]), "hole");
    // The circle stands on the side, but not in its middle.
    let off = vec![
        line("outer", 39.0, 0.0, 65.0, 0.0),
        line("outer", 0.0, 16.0, 0.0, 20.0),
        circle("side", 50.0, 0.0, 8.0),
        circle("hole", 50.0, 30.0, 8.0),
    ];
    same_with("circle off the middle", &off, "hole");
}

/// A window that is drawn as short dashes, which are no specks.
#[test]
fn an_island_in_a_window_of_short_dashes_is_unsure() {
    let [x, y, w, h] = WINDOW;
    let mut dashes = Vec::new();
    for k in 0..20 {
        let (s, t) = (x + 4.0 * f64::from(k), y + 2.5 * f64::from(k));
        for v in [y, y + h] {
            dashes.push(line("window", s, v, s + 1.5, v));
        }
        for u in [x, x + w] {
            dashes.push(line("window", u, t, u, t + 1.2));
        }
    }
    let input = with(plate(dashes), [circle("island", 60.0, 45.0, 10.0)]);
    same("dashes", &input, &["island"]);
}

/// Three sides of a hexagon in two runs: the hole stands in the opening between them.
#[test]
fn a_hole_in_the_opening_between_two_runs_is_unsure() {
    let input = [
        line("outer", 30.0, 0.0, 80.0, 0.0),
        line("outer", 110.0, 40.0, 80.0, 80.0),
        line("outer", 80.0, 80.0, 30.0, 80.0),
        circle("hole", 20.0, 40.0, 4.0),
    ];
    same("hexagon", &input, &["hole"]);
}
