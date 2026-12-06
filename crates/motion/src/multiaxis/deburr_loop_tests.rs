//! Pins of the multi-axis Deburr on a closed inner loop (#5636): the
//! mouth of a window with rounded corners, where the upright cone at
//! one edge segment stands over the breaks of its neighbours.
use super::{params, run};
use crate::geometry::{Point3, Triangle};
use crate::multiaxis::DeburrAxisMode;

/// Facets on each corner arc of the window.
const ARC: usize = 6;
const TOP: f64 = 20.0;

/// The window's mouth loop, counter-clockwise seen from +Z: 30 x 20
/// about the origin with R4 corners (the opening of #5636).
fn mouth() -> Vec<(f64, f64)> {
    let (hx, hy, r) = (15.0, 10.0, 4.0);
    let mut out = Vec::new();
    for (k, (cx, cy)) in [(hx - r, hy - r), (r - hx, hy - r), (r - hx, r - hy), (hx - r, r - hy)].into_iter().enumerate() {
        for i in 0..=ARC {
            let th = (k as f64 + i as f64 / ARC as f64) * std::f64::consts::FRAC_PI_2;
            out.push((cx + r * th.cos(), cy + r * th.sin()));
        }
    }
    out
}

/// A closed block, 20 mm tall, with the window right through it. Its
/// outline is the mouth scaled by 2.5, so each face is a plain strip.
fn window_block() -> Vec<Triangle> {
    let inner = mouth();
    let n = inner.len();
    let at = |(x, y): (f64, f64), k: f64, z: f64| Point3::new(x * k, y * k, z);
    let mut f = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let (it0, it1, ot0, ot1) = (at(inner[i], 1.0, TOP), at(inner[j], 1.0, TOP), at(inner[i], 2.5, TOP), at(inner[j], 2.5, TOP));
        let (ib0, ib1, ob0, ob1) = (at(inner[i], 1.0, 0.0), at(inner[j], 1.0, 0.0), at(inner[i], 2.5, 0.0), at(inner[j], 2.5, 0.0));
        for (a, b, c) in [
            (it0, ot0, ot1), // top, +Z
            (it0, ot1, it1),
            (ib0, ob1, ob0), // bottom, -Z
            (ib0, ib1, ob1),
            (ob0, ob1, ot1), // outer wall, outward
            (ob0, ot1, ot0),
            (ib0, it1, ib1), // window wall, into the opening
            (ib0, it0, it1),
        ] {
            f.push(Triangle { a, b, c });
        }
    }
    f
}

fn in_mouth(p: &Point3) -> bool {
    p.x.abs() < 15.0 + 1e-6 && p.y.abs() < 10.0 + 1e-6 && (p.z - TOP).abs() < 1e-6
}

fn len(a: Point3, b: Point3) -> f64 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt()
}

#[test]
fn a_closed_window_mouth_is_broken_all_the_way_round() {
    let loop_pts = mouth();
    let n = loop_pts.len();
    let round: f64 = (0..n)
        .map(|i| {
            let (a, b) = (loop_pts[i], loop_pts[(i + 1) % n]);
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .sum();
    for (mode, tilt) in [(DeburrAxisMode::Axis5, 30.0), (DeburrAxisMode::Axis5, 85.0), (DeburrAxisMode::Axis4, 85.0)] {
        let mut p = params(mode, tilt);
        p.base.width = 1.4142;
        p.base.top_z = TOP;
        p.base.bottom_z = 10.0;
        p.base.clearance_z = 60.0;
        p.base.min_edge_angle_deg = 30.0; // not the 15-deg creases of the faceted outline
        let path = run(&window_block(), &p).expect("the mouth breaks");
        let cut: f64 = path
            .breaks
            .iter()
            .flat_map(|b| b.edge.windows(2))
            .filter(|w| in_mouth(&w[0]) && in_mouth(&w[1]))
            .map(|w| len(w[0], w[1]))
            .sum();
        assert!(
            cut >= round - 1e-6,
            "{mode:?} at {tilt} deg breaks {cut:.2} mm of the {round:.2} mm mouth loop; notes: {:?}",
            path.notes
        );
    }
}
