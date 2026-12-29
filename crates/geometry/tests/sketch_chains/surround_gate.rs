//! #9675, reviews 6541998477 and 6542281988 of #9707: no open piece gets a proof of a mark while it can
//! be a side together with other open pieces, or while its run is an outline with a gap. Each drawing
//! is read in all forms of `surround_forms`.
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{cross, path, turned, unsure, with};
use super::surround_forms::forms;
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;
use std::f64::consts::{PI, TAU};

const NONE: [&str; 0] = [];

/// The forms of `input` in which `layer` is not among the unsure chains.
fn lost(tag: &str, input: &[LayeredPrimitive], layer: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (form, drawing) in forms(input) {
        if !unsure(&drawing).iter().any(|l| l == layer) {
            out.push(format!("{tag}, {form}"));
        }
    }
    out
}

/// No form of any of `drawings` reads `layer` as sure.
fn all_held(layer: &str, drawings: impl IntoIterator<Item = (String, Vec<LayeredPrimitive>)>) {
    let mut out = Vec::new();
    for (tag, input) in drawings {
        out.extend(lost(&tag, &input, layer));
    }
    let first: Vec<_> = out.iter().take(6).collect();
    assert!(out.is_empty(), "{} not held: {first:#?}", out.len());
}

/// `n` flats with their corners on a circle of radius `r`. Each corner in `open` has a gap of `gap`,
/// and the others are closed.
fn flats(n: usize, r: f64, gap: f64, open: &[usize]) -> Vec<LayeredPrimitive> {
    let corner = |k: usize| {
        let (s, c) = (TAU * k as f64 / n as f64 + 0.3).sin_cos();
        (r * c, r * s)
    };
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (corner(k), corner(k + 1));
        // The two ends at a corner stand `gap` apart.
        let part = 0.5 * gap / (PI / n as f64).cos() / (b.0 - a.0).hypot(b.1 - a.1);
        let at = |t: f64| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
        let from = if open.contains(&k) { part } else { 0.0 };
        let to = if open.contains(&((k + 1) % n)) {
            1.0 - part
        } else {
            1.0
        };
        out.extend(path("flats", &[at(from), at(to)]));
    }
    out
}

/// The table of flats in a bar: each flat has its two ends near the rim, as a bend line has.
#[test]
fn a_bore_in_flats_of_a_bar_is_unsure() {
    let bar = |sides: Vec<LayeredPrimitive>| {
        let round = [
            circle("bar", 0.0, 0.0, 50.0),
            circle("bore", 0.0, 0.0, 10.0),
        ];
        with(sides, round)
    };
    let mut drawings = Vec::new();
    for n in [3, 4, 6] {
        let all: Vec<usize> = (0..n).collect();
        for gap in [0.02, 0.3, 0.6, 2.0, 6.0] {
            let tag = format!("{n} flats, {gap}");
            drawings.push((tag, bar(flats(n, 49.6, gap, &all))));
        }
        for off in [0.0, 0.1, 0.5, 0.99, 1.2, 2.0] {
            for gap in [0.02, 0.05, 0.5] {
                let tag = format!("{n} flats, {off} from the rim, one corner {gap}");
                drawings.push((tag, bar(flats(n, 50.0 - off, gap, &[1]))));
            }
        }
    }
    all_held("bore", drawings);
}

/// Flats whose corners the bar cuts off stand far from each other, and the centre lines of the bar
/// cross each of them.
#[test]
fn a_bore_in_flats_with_wide_corners_is_unsure() {
    let chord = |at: f64| (50.0f64 * 50.0 - at * at).sqrt() - 0.3;
    let mut drawings = Vec::new();
    for at in [36.0, 40.0, 46.0] {
        let c = chord(at);
        let sides = [
            line("flats", -c, -at, c, -at),
            line("flats", at, -c, at, c),
            line("flats", c, at, -c, at),
            line("flats", -at, c, -at, -c),
        ];
        let round = [
            circle("bar", 0.0, 0.0, 50.0),
            circle("bore", 0.0, 0.0, 10.0),
        ];
        let four = with(sides.to_vec(), round.clone());
        let marked = with(four.clone(), cross(0.0, 0.0, 56.0));
        let three = with(sides[1..].to_vec(), round);
        drawings.push((format!("four at {at}"), four));
        drawings.push((format!("centre lines at {at}"), marked));
        drawings.push((format!("three at {at}"), three));
    }
    all_held("bore", drawings);
}

/// The table of circles on 0 to 4 sides of a plate without its fillets: each side goes past its circle
/// as a centre line does.
#[test]
fn a_hole_in_a_plate_with_circles_on_its_sides_is_unsure() {
    let mut drawings = Vec::new();
    for count in 0..=4usize {
        for r in [6.0, 7.0, 8.0] {
            let sides = [
                line("outer", 10.0, 0.0, 30.0, 0.0),
                line("outer", 40.0, 10.0, 40.0, 30.0),
                line("outer", 30.0, 40.0, 10.0, 40.0),
                line("outer", 0.0, 30.0, 0.0, 10.0),
            ];
            let on = [(20.0, 0.0), (40.0, 20.0), (20.0, 40.0), (0.0, 20.0)];
            let on = on.iter().take(count).map(|&(x, y)| circle("on", x, y, r));
            let input = with(sides.to_vec(), on);
            let tag = format!("{count} circles of {r}");
            drawings.push((tag, with(input, [circle("hole", 20.0, 20.0, 5.0)])));
        }
        // The square of review 6542281988: only one corner is open.
        for gap in [0.02, 0.5, 5.0] {
            let sides = path(
                "outer",
                &[
                    (gap, 0.0),
                    (60.0, 0.0),
                    (60.0, 60.0),
                    (0.0, 60.0),
                    (0.0, 0.0),
                ],
            );
            let on = [(30.0, 0.0), (60.0, 30.0), (30.0, 60.0), (0.0, 30.0)];
            let on = on
                .iter()
                .take(count)
                .map(|&(x, y)| circle("on", x, y, 15.0));
            let input = with(sides, on);
            let tag = format!("square, {count} circles, gap {gap}");
            drawings.push((tag, with(input, [circle("hole", 30.0, 30.0, 8.0)])));
        }
    }
    all_held("hole", drawings);
}

/// Two long sides with a circle on each, and an open corner of 5 mm: `main` holds a hole near the
/// corner.
#[test]
fn a_hole_near_a_corner_of_two_sides_with_circles_is_unsure() {
    let input = [
        line("outer", 5.0, 0.0, 65.0, 0.0),
        line("outer", 0.0, 5.0, 0.0, 65.0),
        circle("on", 35.0, 0.0, 20.0),
        circle("on", 0.0, 35.0, 20.0),
        circle("hole", 8.0, 8.0, 3.0),
    ];
    all_held("hole", [("corner".to_owned(), input.to_vec())]);
}

/// A whole outline with a gap is no dimension of its own hole, when a slot or a neck is as wide as the
/// hole.
#[test]
fn a_hole_as_wide_as_a_slot_or_a_neck_is_unsure() {
    let slot = |gap: f64| {
        path(
            "outer",
            &[
                (gap, 0.0),
                (100.0, 0.0),
                (100.0, 80.0),
                (60.0, 80.0),
                (60.0, 55.0),
                (40.0, 55.0),
                (40.0, 80.0),
                (0.0, 80.0),
                (0.0, 0.0),
            ],
        )
    };
    let neck = |gap: f64| {
        path(
            "outer",
            &[
                (gap, 0.0),
                (100.0, 0.0),
                (100.0, 60.0),
                (60.0, 60.0),
                (60.0, 80.0),
                (40.0, 80.0),
                (40.0, 60.0),
                (0.0, 60.0),
                (0.0, 0.0),
            ],
        )
    };
    let mut drawings = Vec::new();
    for gap in [0.02, 0.5, 3.0, 20.0] {
        let round = circle("hole", 50.0, 30.0, 10.0);
        drawings.push((format!("slot {gap}"), with(slot(gap), [round.clone()])));
        drawings.push((format!("neck {gap}"), with(neck(gap), [round])));
        let pocket = rect("hole", 40.0, 20.0, 60.0, 40.0);
        drawings.push((
            format!("slot, pocket {gap}"),
            with(slot(gap), pocket.clone()),
        ));
        drawings.push((format!("neck, pocket {gap}"), with(neck(gap), pocket)));
    }
    all_held("hole", drawings);
}

/// Two lugs of an outline that lost only the arc: the free ends stand on a side of the hull, where
/// rounding can make a corner of 180 degrees. The answer is the same for each angle.
#[test]
fn a_hole_in_a_lost_lug_reads_the_same_at_each_angle() {
    for (h, r) in [(60.0, 30.0), (60.0, 35.0), (40.0, 26.0), (40.0, 40.0)] {
        let plate = path(
            "outer",
            &[
                (50.0 - r, h),
                (0.0, h),
                (0.0, 0.0),
                (100.0, 0.0),
                (100.0, h),
                (50.0 + r, h),
            ],
        );
        let input = with(plate, [circle("hole", 50.0, h + 0.5 * r, 5.0)]);
        let sure: Vec<i32> = (0..360)
            .filter(|&k| unsure(&turned(&input, f64::from(k) * PI / 180.0)) != ["hole"])
            .collect();
        assert!(sure.is_empty(), "h {h}, r {r}: {sure:?}");
    }
}

/// A circle on a side of a broken outline, and the hole in this circle: the closed outline crosses the
/// circle, so neither of the two has a sure side. When a side only ends in the circle, the hole in it is
/// not sure. `main` refuses these holes.
#[test]
fn a_hole_in_a_circle_that_a_side_goes_into_is_unsure() {
    let sides = |gap: f64| {
        path(
            "outer",
            &[
                (gap, 0.0),
                (90.0, 0.0),
                (90.0, 45.0),
                (0.0, 45.0),
                (0.0, 0.0),
            ],
        )
    };
    let mut drawings = Vec::new();
    for gap in [0.02, 0.5, 4.0] {
        let round = [
            circle("on", 45.0, 0.0, 26.0),
            circle("hole", 50.0, 12.0, 2.0),
        ];
        drawings.push((format!("through, {gap}"), with(sides(gap), round)));
    }
    // The lower side stops 8 mm before the corner, inside the circle.
    let round = [
        circle("on", 30.0, 0.0, 26.0),
        circle("hole", 24.0, 12.0, 3.0),
    ];
    drawings.push(("ends in".to_owned(), with(sides(8.0), round)));
    all_held("hole", drawings);
}

/// A very small outline with a gap is no stroke of a text.
#[test]
fn a_hole_in_a_very_small_outline_is_unsure() {
    let sides = path(
        "outer",
        &[
            (0.05, 0.0),
            (0.45, 0.0),
            (0.45, 0.45),
            (0.0, 0.45),
            (0.0, 0.0),
        ],
    );
    let input = with(sides, [circle("hole", 0.22, 0.22, 0.1)]);
    all_held("hole", [("small".to_owned(), input)]);
}

/// Two flats of a triangle in a bar: the third one is lost. Two lines go round nothing, and only their
/// corner says that they are no bend lines.
#[test]
fn a_bore_in_two_flats_with_a_corner_is_unsure() {
    let round = [
        circle("bar", 0.0, 0.0, 50.0),
        circle("bore", 0.0, 0.0, 8.0),
    ];
    let drawings = [0.02, 0.6, 2.0].map(|gap| {
        let two = flats(3, 49.6, gap, &[1])[..2].to_vec();
        (format!("gap {gap}"), with(two, round.clone()))
    });
    all_held("bore", drawings);
}

/// A side with a circle and a mark across it: the mark has a different length, so the two look like the
/// centre lines of the circle.
#[test]
fn a_hole_in_a_plate_with_circles_and_marks_on_its_sides_is_unsure() {
    let side = |x: f64, y: f64| {
        let (dx, dy) = if y == 20.0 { (0.0, 10.0) } else { (10.0, 0.0) };
        [
            line("outer", x - dx, y - dy, x + dx, y + dy),
            line("marks", x - 0.8 * dy, y - 0.8 * dx, x + 0.8 * dy, y + 0.8 * dx),
            circle("on", x, y, 7.0),
        ]
    };
    let four = [(20.0, 0.0), (40.0, 20.0), (20.0, 40.0), (0.0, 20.0)];
    let sides: Vec<_> = four.iter().flat_map(|&(x, y)| side(x, y)).collect();
    let input = with(sides, [circle("hole", 20.0, 20.0, 5.0)]);
    all_held("hole", [("marks".to_owned(), input)]);
}

/// A pocket whose rim stands on a side of a corner that is left: the side is no line that is drawn
/// again.
#[test]
fn a_pocket_on_a_side_with_a_corner_is_unsure() {
    let drawings = [0.02, 1.0].map(|gap| {
        let sides = [
            line("outer", gap, 0.0, 100.0, 0.0),
            line("outer", 0.0, gap, 0.0, 60.0),
        ];
        let pocket = rect("pocket", 5.0, 0.0, 95.0, 40.0);
        (format!("gap {gap}"), with(sides.to_vec(), pocket))
    });
    all_held("pocket", drawings);
}

/// A tab with its two shoulders, and a pocket that is exactly as wide as the tab. A dimension of the
/// pocket has nothing outside of its two extension lines.
#[test]
fn a_pocket_below_a_tab_with_shoulders_is_unsure() {
    let tab = path(
        "outer",
        &[
            (0.0, 60.0),
            (40.0, 60.0),
            (40.0, 80.0),
            (60.0, 80.0),
            (60.0, 60.0),
            (100.0, 60.0),
        ],
    );
    let input = with(tab, rect("pocket", 40.0, 20.0, 60.0, 40.0));
    all_held("pocket", [("tab".to_owned(), input)]);
}

/// The good drawings that stand next to the refused ones and keep their Auto side.
#[test]
fn marks_that_go_round_nothing_are_sure() {
    let same = |tag: &str, input: Vec<LayeredPrimitive>| {
        for (form, drawing) in forms(&input) {
            assert_eq!(unsure(&drawing), NONE, "{tag}, {form}");
        }
    };
    let good = || {
        with(
            rect("plate", 0.0, 0.0, 120.0, 90.0),
            [circle("hole", 60.0, 45.0, 8.0)],
        )
    };
    let grid = [
        line("bend", 20.0, 0.5, 20.0, 89.5),
        line("bend", 100.0, 0.5, 100.0, 89.5),
        line("bend", 0.5, 15.0, 119.5, 15.0),
        line("bend", 0.5, 75.0, 119.5, 75.0),
    ];
    same("two bends", with(good(), grid[..2].to_vec()));
    same("four bends that cross", with(good(), grid.to_vec()));
    // Each bend line as dashes: the lines cross, and no dash goes round the hole.
    let dashed = (0..4).flat_map(|k| {
        let (a, b) = (30.0 * f64::from(k), 22.5 * f64::from(k));
        [
            line("bend", 20.0, b + 0.5, 20.0, b + 14.5),
            line("bend", 100.0, b + 0.5, 100.0, b + 14.5),
            line("bend", a + 0.5, 12.0, a + 19.5, 12.0),
            line("bend", a + 0.5, 78.0, a + 19.5, 78.0),
        ]
    });
    // The last dash of each line ends at the rim.
    let ends = [
        line("bend", 20.0, 84.0, 20.0, 89.5),
        line("bend", 100.0, 84.0, 100.0, 89.5),
        line("bend", 113.0, 12.0, 119.5, 12.0),
        line("bend", 113.0, 78.0, 119.5, 78.0),
    ];
    same("dashed bends", with(with(good(), dashed), ends));
    let flange = [
        circle("flange", 0.0, 0.0, 40.0),
        circle("bore", 0.0, 0.0, 12.0),
        line("marks", -46.0, 0.0, 46.0, 0.0),
        line("marks", 0.0, -44.0, 0.0, 44.0),
    ];
    same("centre lines of two lengths", flange.to_vec());
}
