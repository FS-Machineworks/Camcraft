//! #9675: the forms that a drawing of the same part can have, and a test that random drawings read
//! the same in each form.
//! Provenance: hand-built sketches of our own; the random numbers are a linear congruence (textbook
//! material).

use super::common::*;
use super::surround::{turned, unsure};
use camcraft_geometry::drawing::{Entity2D, LayeredEntity as LayeredPrimitive};
use std::f64::consts::PI;

/// The mirror image at the y axis.
fn mirrored(input: &[LayeredPrimitive]) -> Vec<LayeredPrimitive> {
    let at = |q: camcraft_geometry::geo2d::Point2| p(-q.x, q.y);
    let image = |item: &LayeredPrimitive| LayeredPrimitive {
        layer: item.layer.clone(),
        primitive: match item.primitive {
            Entity2D::Line { start, end } => Entity2D::Line {
                start: at(start),
                end: at(end),
            },
            Entity2D::Circle { center, radius } => Entity2D::Circle {
                center: at(center),
                radius,
            },
            Entity2D::Arc {
                center,
                radius,
                start_angle,
                sweep_angle,
            } => Entity2D::Arc {
                center: at(center),
                radius,
                start_angle: PI - start_angle,
                sweep_angle: -sweep_angle,
            },
        },
    };
    input.iter().map(image).collect()
}

/// Each line and each arc as two pieces, which meet at the part `at` of its length.
fn split(input: &[LayeredPrimitive], at: f64) -> Vec<LayeredPrimitive> {
    let halves = |item: &LayeredPrimitive| {
        let on = |primitive| LayeredPrimitive {
            layer: item.layer.clone(),
            primitive,
        };
        match item.primitive {
            Entity2D::Line { start, end } => {
                let m = p(
                    start.x + at * (end.x - start.x),
                    start.y + at * (end.y - start.y),
                );
                vec![
                    on(Entity2D::Line { start, end: m }),
                    on(Entity2D::Line { start: m, end }),
                ]
            }
            Entity2D::Arc {
                center,
                radius,
                start_angle,
                sweep_angle,
            } => {
                let part = |from: f64, to: f64| {
                    on(Entity2D::Arc {
                        center,
                        radius,
                        start_angle: start_angle + from * sweep_angle,
                        sweep_angle: (to - from) * sweep_angle,
                    })
                };
                vec![part(0.0, at), part(at, 1.0)]
            }
            Entity2D::Circle { .. } => vec![item.clone()],
        }
    };
    input.iter().flat_map(halves).collect()
}

/// `input` in each form that a drawing of the same part can have.
pub(super) fn forms(input: &[LayeredPrimitive]) -> Vec<(String, Vec<LayeredPrimitive>)> {
    let mut back: Vec<_> = input.iter().map(flip).collect();
    back.reverse();
    let made = [
        ("as drawn", input.to_vec()),
        ("mirrored", mirrored(input)),
        ("reversed", back.clone()),
        ("split", split(input, 0.5)),
        ("split off the middle", split(input, 0.3)),
        ("mirrored, reversed and split", split(&mirrored(&back), 0.5)),
    ];
    let mut out = Vec::new();
    for (name, form) in made {
        for quarter in 1..4 {
            let angle = f64::from(quarter) * PI / 2.0;
            out.push((format!("{name}, turned {angle}"), turned(&form, angle)));
        }
        for angle in [0.4, 2.2, 4.1] {
            out.push((format!("{name}, turned {angle}"), turned(&form, angle)));
        }
        out.push((name.to_owned(), form));
    }
    out
}

/// Loose lines and arcs at random places, with and without a plate round them, and three holes.
#[test]
fn a_random_drawing_reads_the_same_in_each_form() {
    let mut state = 9675u64;
    let mut next = |lo: f64, hi: f64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (lo + (hi - lo) * ((state >> 33) as f64 / (1u64 << 31) as f64)).round()
    };
    let (mut sure, mut not_sure) = (0, 0);
    for number in 0..150 {
        let mut input = Vec::new();
        if number % 2 == 0 {
            input.extend(rect("plate", -20.5, -20.5, 140.5, 110.5));
        }
        for _ in 0..1 + number % 5 {
            let (x, y) = (next(0.0, 120.0), next(0.0, 90.0));
            input.push(match next(0.0, 2.0) as i32 {
                0 => {
                    let (start, sweep) = (0.1 * next(0.0, 60.0), 0.1 * next(3.0, 50.0));
                    arc("open", x, y, next(3.0, 40.0), start, sweep)
                }
                1 => line("open", x, y, next(0.0, 120.0) + 0.5, y),
                _ => line("open", x, y, next(0.0, 120.0) + 0.5, next(0.0, 90.0)),
            });
        }
        for (layer, x) in [("a", 20.0), ("b", 60.0), ("c", 100.0)] {
            input.push(circle(layer, x, next(10.0, 80.0), next(3.0, 12.0)));
        }
        let says = unsure(&input);
        for (form, drawing) in forms(&input) {
            assert_eq!(unsure(&drawing), says, "{number}, {form}: {input:?}");
        }
        not_sure += says.len();
        sure += 3usize.saturating_sub(says.len());
    }
    // The drawings are no proof when all of them read in one way.
    assert!(sure > 30 && not_sure > 30, "{sure} and {not_sure}");
}
