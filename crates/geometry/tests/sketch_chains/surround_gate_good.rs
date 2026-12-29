//! #9675: the good drawings that stand next to the refused ones of `surround_gate`. Each one is read in all
//! forms of `surround_forms`.
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{unsure, with};
use super::surround_forms::forms;
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;

const NONE: [&str; 0] = [];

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
    let flange = [
        circle("flange", 0.0, 0.0, 40.0),
        circle("bore", 0.0, 0.0, 12.0),
        line("marks", -46.0, 0.0, 46.0, 0.0),
        line("marks", 0.0, -44.0, 0.0, 44.0),
    ];
    same("centre lines of two lengths", flange.to_vec());
}
