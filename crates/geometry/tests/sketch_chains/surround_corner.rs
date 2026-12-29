//! #9675, reviews 6548206019 and 6548507915 of #9707: an end of a line is free only when nothing else of
//! the outline is within the gap: no end, no body of another side, and no notch between two pieces of
//! its own side. A grid of broken outlines, and the plates of the two reviews. The windows and the marks are
//! in `surround_corner_marks`.
//! Provenance: hand-built sketches of our own; the grid is made by the test.

use super::common::*;
use super::surround::{path, turned, unsure, with};
use super::surround_gate::all_held;
use camcraft_geometry::drawing::LayeredEntity as LayeredPrimitive;
use std::f64::consts::TAU;

type At = (f64, f64);

/// How a side ends at a corner, in millimetres before the corner; less than 0 is past it.
#[derive(Clone, Copy, Debug)]
struct Corner {
    from: f64,
    to: f64,
}

/// How a side is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn {
    Whole,
    /// In two pieces with this gap in the middle.
    Two(f64),
    /// In two pieces with a closed notch of 8 mm by 6 mm between them, into the outline.
    Notch,
}

/// The mark across the middle of each side, as a part of the length of the side.
const MARKS: [f64; 3] = [0.0, 1.0, 0.7];

/// The point at `t` along the way from `a` to `b`, and `off` to the left of it.
fn on(a: At, b: At, t: f64, off: f64) -> At {
    let long = (b.0 - a.0).hypot(b.1 - a.1);
    let u = ((b.0 - a.0) / long, (b.1 - a.1) / long);
    (a.0 + t * u.0 - off * u.1, a.1 + t * u.1 + off * u.0)
}

/// The outline through `pts`, counterclockwise. The corners in `open` are drawn as `corner` says, and the
/// others are closed.
fn outline(
    pts: &[At],
    corner: Corner,
    open: impl Fn(usize) -> bool,
    drawn: Drawn,
    mark: f64,
) -> Vec<LayeredPrimitive> {
    let mut out = Vec::new();
    for (k, &a) in pts.iter().enumerate() {
        let next = (k + 1) % pts.len();
        let b = pts[next];
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        let from = if open(k) { corner.from } else { 0.0 };
        let to = long - if open(next) { corner.to } else { 0.0 };
        let (at, middle) = (|t: f64, off: f64| on(a, b, t, off), 0.5 * (from + to));
        let side = |way: &[At]| path("outer", way);
        match drawn {
            Drawn::Whole => out.extend(side(&[at(from, 0.0), at(to, 0.0)])),
            Drawn::Two(gap) => {
                out.extend(side(&[at(from, 0.0), at(middle - 0.5 * gap, 0.0)]));
                out.extend(side(&[at(middle + 0.5 * gap, 0.0), at(to, 0.0)]));
            }
            Drawn::Notch => out.extend(side(&[
                at(from, 0.0),
                at(middle - 4.0, 0.0),
                at(middle - 4.0, 6.0),
                at(middle + 4.0, 6.0),
                at(middle + 4.0, 0.0),
                at(to, 0.0),
            ])),
        }
        let half = 0.5 * mark * (to - from);
        if half > 0.0 {
            out.extend(path("marks", &[at(middle, -half), at(middle, half)]));
        }
    }
    out
}

/// The shapes of the grid, each with a place for the hole: equal and unequal sides.
fn shapes() -> Vec<(&'static str, Vec<At>, At)> {
    let round = |n: usize, r: f64| {
        let at = |k: usize| {
            let (s, c) = (TAU * k as f64 / n as f64).sin_cos();
            (r * c, r * s)
        };
        (0..n).map(at).collect::<Vec<_>>()
    };
    let block = |w: f64, h: f64| vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)];
    vec![
        ("square", block(60.0, 60.0), (30.0, 30.0)),
        ("plate", block(100.0, 60.0), (80.0, 18.0)),
        ("triangle", round(3, 60.0), (0.0, 0.0)),
        ("hexagon", round(6, 50.0), (10.0, 5.0)),
    ]
}

/// The kinds of open corners: `gap` is the distance from the end to the other side.
fn corners(gap: f64) -> [Corner; 5] {
    let of = |from, to| Corner { from, to };
    [
        of(gap, 0.0),
        of(gap, gap),
        // One side goes on past the corner, and the next one starts on it or `gap` before it.
        of(gap, -5.0),
        of(gap, -1.0),
        // Both sides go on.
        of(-5.0, -5.0 - gap),
    ]
}

/// Each drawing of the grid is an outline round the hole, so the hole has no Auto side in any of them.
/// The closed outline of the same shape is the row that proves the grid: there the hole is sure.
#[test]
fn a_hole_in_each_outline_of_the_grid_is_unsure() {
    let mut not_held = Vec::new();
    let mut read = 0;
    for (name, pts, (x, y)) in shapes() {
        let hole = || circle("hole", x, y, 5.0);
        let shut = Corner { from: 0.0, to: 0.0 };
        for drawn in [Drawn::Whole, Drawn::Notch] {
            let closed = with(outline(&pts, shut, |_| false, drawn, 0.0), [hole()]);
            assert_eq!(unsure(&closed), [""; 0], "{name}, {drawn:?}");
        }
        for gap in [0.0, 0.02, 0.5, 2.0, 2.99, 3.01, 4.0, 6.0] {
            for corner in corners(gap) {
                let is_shut = corner.from.abs().max(corner.to.abs()) < 0.01;
                for drawn in [
                    Drawn::Whole,
                    Drawn::Two(0.02),
                    Drawn::Two(2.0),
                    Drawn::Two(6.0),
                    Drawn::Notch,
                ] {
                    if is_shut && !matches!(drawn, Drawn::Two(_)) {
                        continue;
                    }
                    for mark in MARKS {
                        for one in [false, true] {
                            let open = |k: usize| !one || k == 1;
                            let sides = outline(&pts, corner, open, drawn, mark);
                            let input = with(sides, [hole()]);
                            for angle in [0.0, 0.4, 2.2] {
                                read += 1;
                                if !unsure(&turned(&input, angle)).contains(&"hole".to_owned()) {
                                    not_held.push(format!(
                                        "{name}, {corner:?}, {drawn:?}, mark {mark}, one {one}, {angle}"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let first: Vec<_> = not_held.iter().take(12).collect();
    assert!(
        not_held.is_empty(),
        "{} of {read}: {first:#?}",
        not_held.len()
    );
    assert!(read > 5000, "{read}");
}

/// Review 6548206019: a plate of 100 x 60 whose sides start on the side before them, each with a mark of
/// its own length.
#[test]
fn a_hole_in_sides_that_end_on_the_next_side_is_unsure() {
    let pts = [(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (0.0, 60.0)];
    let mut drawings = Vec::new();
    for (from, to) in [
        (0.02, 0.0),
        (2.0, 2.0),
        (0.0, -5.0),
        (0.02, -5.0),
        (0.0, -8.0),
        (-5.0, -5.0),
        (-8.0, -8.0),
    ] {
        for mark in MARKS {
            let sides = outline(&pts, Corner { from, to }, |_| true, Drawn::Whole, mark);
            let input = with(sides, [circle("hole", 84.0, 14.0, 8.0)]);
            drawings.push((format!("{from}, {to}, mark {mark}"), input));
        }
        // Three of the four sides have a mark.
        let mut sides = outline(&pts, Corner { from, to }, |_| true, Drawn::Whole, 1.0);
        sides.pop();
        let input = with(sides, [circle("hole", 84.0, 14.0, 8.0)]);
        drawings.push((format!("{from}, {to}, three marks"), input));
    }
    // Review 6548507915: the square of 40 mm.
    let pts = [(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)];
    for to in [-4.0, -8.0] {
        let sides = outline(&pts, Corner { from: 0.0, to }, |_| true, Drawn::Whole, 1.0);
        let input = with(sides, [circle("hole", 20.0, 20.0, 6.0)]);
        drawings.push((format!("square, {to}"), input));
    }
    all_held("hole", drawings);
}

/// Review 6548507915, drawing A: the upper side has a notch between its two pieces, with closed corners.
/// The four corners of the plate are open.
#[test]
fn a_hole_below_a_notch_in_a_side_is_unsure() {
    let mut drawings = Vec::new();
    for gap in [0.0, 0.02, 2.0] {
        for open in [5.0, 8.0] {
            for has_marks in [false, true] {
                for x in [30.0, 50.0, 75.0] {
                    let mut input = vec![
                        line("outer", open, 0.0, 100.0 - open, 0.0),
                        line("outer", 100.0, open, 100.0, 80.0 - open),
                        line("outer", 100.0 - open, 80.0, 60.0 + gap, 80.0),
                        line("outer", 60.0, 80.0 - gap, 60.0, 60.0 + gap),
                        line("outer", 60.0 - gap, 60.0, 40.0 + gap, 60.0),
                        line("outer", 40.0, 60.0 + gap, 40.0, 80.0 - gap),
                        line("outer", 40.0 - gap, 80.0, open, 80.0),
                        line("outer", 0.0, 80.0 - open, 0.0, open),
                        circle("hole", x, 40.0, 5.0),
                    ];
                    if has_marks {
                        let (w, h) = (50.0 - open, 40.0 - open);
                        input.extend([
                            line("marks", 50.0, -w, 50.0, w),
                            line("marks", 50.0, 80.0 - w, 50.0, 80.0 + w),
                            line("marks", -h, 40.0, h, 40.0),
                            line("marks", 100.0 - h, 40.0, 100.0 + h, 40.0),
                        ]);
                    }
                    drawings.push((format!("{gap}, {open}, {has_marks}, {x}"), input));
                }
            }
        }
    }
    all_held("hole", drawings);
}
