//! #9675: a 2D Contour and a 2D Chamfer of a ring in three broken outlines that read as good
//! ones: a window with wide open corners, a window that lost one side, and a plate that lost its
//! fillets and has a circle on a side. The ring has no sure Auto side, so each cut refuses. The
//! same drawings with the outline closed are cut on the right side.
//! #9642: the same for a round plate and a rectangle that lost half of the outline.
//! Gate map: covers app::operation (dxf_outline, contour_sketch_pick, chamfer_sketch).
//! Provenance: our own tests over our own made-up drawings.

use super::broken_outline::{chamfer, cut, layer, refuses};
use super::*;

/// Lines on `layer`.
fn lines(layer: &str, all: &[[f64; 4]]) -> String {
    all.iter().map(|[x, y, u, v]| format!("0\nLINE\n8\n{layer}\n10\n{x}\n20\n{y}\n11\n{u}\n21\n{v}\n")).collect()
}

fn circle(layer: &str, [x, y, r]: [f64; 3]) -> String {
    format!("0\nCIRCLE\n8\n{layer}\n10\n{x}\n20\n{y}\n40\n{r}\n")
}

/// The four sides from (`x`, `y`) to (`u`, `v`), which stop `gap` before each corner.
fn sides(layer: &str, [x, y, u, v]: [f64; 4], gap: f64) -> String {
    let g = gap;
    lines(layer, &[[x + g, y, u - g, y], [u, y + g, u, v - g], [u - g, v, x + g, v], [x, v - g, x, y + g]])
}

fn drawing(entities: &str) -> String {
    format!("0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n{entities}0\nENDSEC\n0\nEOF\n")
}

const PLATE: [f64; 4] = [0.0, 0.0, 120.0, 90.0];

/// A plate, a window with corners that are open by `gap`, and an island on the layer `ring`.
fn open_corners(gap: f64) -> String {
    drawing(&(sides("outer", PLATE, 0.0) + &sides("window", [20.0, 20.0, 100.0, 70.0], gap) + &circle("ring", [60.0, 45.0, 10.0])))
}

/// A plate, a window of three sides or of the first two, and an island.
fn triangle(closed: bool) -> String {
    let all = [[10.0, 10.0, 110.0, 10.0], [10.0, 10.0, 60.0, 80.0], [60.0, 80.0, 110.0, 10.0]];
    drawing(&(sides("outer", PLATE, 0.0) + &lines("window", &all[..if closed { 3 } else { 2 }]) + &circle("ring", [50.0, 32.0, 8.0])))
}

/// A plate of 100 x 60 whose sides stop `gap` before each corner, a hole, and circles on the sides.
fn circles_on_sides(gap: f64, circles: usize) -> String {
    let on: String = [[50.0, 0.0, 6.0], [50.0, 60.0, 6.0]][..circles].iter().map(|&c| circle("side", c)).collect();
    drawing(&(sides("window", [0.0, 0.0, 100.0, 60.0], gap) + &on + &circle("ring", [50.0, 30.0, 8.0])))
}

#[test]
fn a_ring_in_an_outline_that_reads_as_a_good_one_refuses_its_auto_side() {
    let mut broken = vec![("triangle".to_owned(), triangle(false))];
    broken.extend([0.4, 0.8, 2.0, 5.0, 8.0, 12.0, 16.0, 20.0].map(|gap| (format!("corners-{gap}"), open_corners(gap))));
    for gap in [5.0, 10.0, 16.0, 20.0] {
        broken.extend((0..3).map(|n| (format!("fillets-{gap}-{n}"), circles_on_sides(gap, n))));
    }
    for (kind, params) in [("contour", stock_contour_params()), ("chamfer", chamfer())] {
        for (tag, dxf) in &broken {
            let tag = format!("9675-{kind}-{tag}");
            let made = cut(&tag, dxf, |_| (layer("ring"), params.clone()));
            refuses(&tag, made, &["cannot determine inside vs outside automatically", "broken outline on layer 'window'"]);
        }
    }
}

/// Review 6534833692 of #9707: the centre line of the plate goes through the circles on its sides.
/// The hole was cut 2 mm too large.
#[test]
fn a_hole_in_a_plate_with_its_centre_line_and_circles_on_its_sides_refuses() {
    for (gap, circles) in [(16.0, 1), (20.0, 2)] {
        let on: String = [[50.0, 0.0, 6.0], [50.0, 60.0, 6.0]][..circles].iter().map(|&c| circle("side", c)).collect();
        let marks = lines("marks", &[[50.0, -10.0, 50.0, 70.0]]);
        let dxf = drawing(&(sides("window", [0.0, 0.0, 100.0, 60.0], gap) + &on + &marks + &circle("ring", [50.0, 30.0, 8.0])));
        for (kind, params) in [("contour", stock_contour_params()), ("chamfer", chamfer())] {
            let tag = format!("9707-{kind}-{gap}");
            let made = cut(&tag, &dxf, |_| (layer("ring"), params));
            refuses(&tag, made, &["cannot determine inside vs outside automatically", "broken outline on layer"]);
        }
    }
}

/// The islands are cut outside: 2 mm for the contour, and the cone rides outside of the edge.
#[test]
fn a_ring_in_the_same_outline_without_a_gap_is_cut_on_its_side() {
    let good = [("corners", open_corners(0.0), [60.0, 45.0, 10.0]), ("triangle", triangle(true), [50.0, 32.0, 8.0])];
    for (tag, dxf, [x, y, r]) in good {
        for (kind, params) in [("contour", stock_contour_params()), ("chamfer", chamfer())] {
            let tag = format!("9675-good-{kind}-{tag}");
            let path = cut(&tag, &dxf, |_| (layer("ring"), params)).unwrap_or_else(|e| panic!("{tag}: {e}"));
            let arcs = path.moves.iter().filter(|m| m.kind == MoveKind::Feed && m.arc.is_some());
            let at = arcs.map(|m| (m.to.x - x).hypot(m.to.y - y)).fold(0.0, f64::max);
            assert!(if kind == "contour" { (at - r - 2.0).abs() < 0.02 } else { at > r }, "{tag}: {at}");
        }
    }
}

/// Half of an outline on the layer `window`, its other half, and a hole.
fn halves() -> [(&'static str, String, String, [f64; 3]); 2] {
    let arc = |from: i32| format!("0\nARC\n8\nwindow\n10\n0\n20\n0\n40\n50\n50\n{from}\n51\n{}\n", from + 180);
    let two = lines("window", &[[0.0, 0.0, 100.0, 0.0], [0.0, 0.0, 0.0, 60.0]]);
    let other = lines("window", &[[100.0, 0.0, 100.0, 60.0], [100.0, 60.0, 0.0, 60.0]]);
    [("round", arc(180), arc(0), [0.0, 20.0, 8.0]), ("sides", two, other, [60.0, 35.0, 8.0])]
}

/// #9642: the pieces that are left cover less than half of the directions from the hole. With its
/// other half the hole is cut inside: 2 mm for the contour.
#[test]
fn a_hole_in_an_outline_that_lost_its_half_refuses_its_auto_side() {
    for (tag, half, other, hole) in halves() {
        for (kind, params) in [("contour", stock_contour_params()), ("chamfer", chamfer())] {
            let tag = format!("9642-{kind}-{tag}");
            let ring = circle("ring", hole);
            let made = cut(&tag, &drawing(&(half.clone() + &ring)), |_| (layer("ring"), params.clone()));
            refuses(&tag, made, &["cannot determine inside vs outside automatically", "broken outline on layer 'window'"]);
            let good = drawing(&(half.clone() + &other + &ring));
            let path = cut(&format!("{tag}-good"), &good, |_| (layer("ring"), params)).unwrap_or_else(|e| panic!("{tag}: {e}"));
            let arcs = path.moves.iter().filter(|m| m.kind == MoveKind::Feed && m.arc.is_some());
            let at = arcs.map(|m| (m.to.x - hole[0]).hypot(m.to.y - hole[1])).fold(0.0, f64::max);
            assert!(if kind == "contour" { (at - hole[2] + 2.0).abs() < 0.02 } else { at < hole[2] }, "{tag}: {at}");
        }
    }
}
