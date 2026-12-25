//! The source law of the V-carve (#9097), on parts made in code.
//! Provenance: our own fixtures; no vendor material.

use super::vcarve_source::carving_shape;
use crate::geometry::slice;
use crate::geometry::{Point3, Triangle};

const TOP: f64 = 10.0;

fn quad(f: &mut Vec<Triangle>, q: [Point3; 4]) {
    f.push(Triangle::new(q[0], q[1], q[2]));
    f.push(Triangle::new(q[0], q[2], q[3]));
}

/// Columns on a grid of 4 mm cells from Z0: `rows[j]` is one row of cells,
/// `#` up to Top, `o` up to `low`, `.` no material.
fn columns(rows: &[&str], low: f64) -> Vec<Triangle> {
    let at = |i: i64, j: i64| -> f64 {
        let row = usize::try_from(j).ok().and_then(|j| rows.get(j));
        match row.and_then(|r| usize::try_from(i).ok().and_then(|i| r.as_bytes().get(i))) {
            Some(b'#') => TOP,
            Some(b'o') => low,
            _ => 0.0,
        }
    };
    let p = Point3::new;
    let mut f = Vec::new();
    for (j, row) in (0i64..).zip(rows) {
        for i in 0..row.len() as i64 {
            let h = at(i, j);
            if h == 0.0 {
                continue;
            }
            let (x0, y0) = (i as f64 * 4.0, j as f64 * 4.0);
            let (x1, y1) = (x0 + 4.0, y0 + 4.0);
            quad(&mut f, [p(x0, y0, h), p(x1, y0, h), p(x1, y1, h), p(x0, y1, h)]);
            quad(&mut f, [p(x0, y0, 0.0), p(x0, y1, 0.0), p(x1, y1, 0.0), p(x1, y0, 0.0)]);
            for (n, a, b) in [
                (at(i + 1, j), (x1, y0), (x1, y1)),
                (at(i - 1, j), (x0, y1), (x0, y0)),
                (at(i, j + 1), (x1, y1), (x0, y1)),
                (at(i, j - 1), (x0, y0), (x1, y0)),
            ] {
                if n < h {
                    quad(&mut f, [p(a.0, a.1, n), p(b.0, b.1, n), p(b.0, b.1, h), p(a.0, a.1, h)]);
                }
            }
        }
    }
    f
}

/// A square ring between Z0 and Top: the half widths of the outer wall and
/// of the hole at (Top, Z0). With `apex`, the hole ends in a point there.
fn ring(outer: (f64, f64), hole: (f64, f64), apex: Option<f64>) -> Vec<Triangle> {
    let c = |r: f64, z: f64| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| Point3::new(x, y, z));
    let (ot, ob, ht, hb) = (c(outer.0, TOP), c(outer.1, 0.0), c(hole.0, TOP), c(hole.1, 0.0));
    let mut f = Vec::new();
    for k in 0..4 {
        let n = (k + 1) % 4;
        quad(&mut f, [ot[k], ot[n], ht[n], ht[k]]);
        quad(&mut f, [ob[k], ob[n], ot[n], ot[k]]);
        match apex {
            Some(z) => f.push(Triangle::new(ht[k], ht[n], Point3::new(0.0, 0.0, z))),
            None => {
                quad(&mut f, [ht[k], ht[n], hb[n], hb[k]]);
                quad(&mut f, [ob[n], ob[k], hb[k], hb[n]]);
            }
        }
    }
    if apex.is_some() {
        quad(&mut f, [ob[3], ob[2], ob[1], ob[0]]);
    }
    f
}

fn judged(f: &[Triangle]) -> Result<(), String> {
    let outline = slice::slice(f, TOP).expect("section at Top");
    assert!(!outline.is_empty(), "the fixture has an outline at Top");
    carving_shape(f, &outline, TOP).map_err(|e| e.to_string())
}

fn refused(f: &[Triangle], words: &str) {
    let why = judged(f).expect_err("an engraved part is refused");
    assert!(why.contains(words) && why.contains("a model of only the letters"), "{why}");
}

#[test]
fn a_model_of_only_letters_is_a_carving_shape() {
    judged(&columns(&["#..", "#..", "###"], 0.0)).expect("an L");
    judged(&columns(&["###", "#.#", "###"], 0.0)).expect("an O");
    judged(&columns(&["###.#", "#.#.#", "###.#"], 0.0)).expect("an O and an I");
}

#[test]
fn letters_with_sloped_walls_are_a_carving_shape() {
    judged(&ring((9.0, 10.0), (3.0, 2.0), None)).expect("draft: wider at the bottom");
    judged(&ring((10.0, 9.0), (2.0, 3.0), None)).expect("undercut: wider at the top");
}

#[test]
fn a_flat_engraving_is_refused_at_each_depth_and_floor_thickness() {
    let l = ["#####", "#o###", "#ooo#", "#####"];
    refused(&columns(&l, 9.8), "flat floor 0.200 mm under Top");
    refused(&columns(&l, 0.3), "flat floor 9.700 mm under Top");
    refused(&columns(&["#####", "#ooo#", "#o#o#", "#ooo#", "#####"], 9.8), "flat floor 0.200 mm");
}

#[test]
fn an_engraving_that_leaves_the_part_or_has_a_through_hole_is_refused() {
    refused(&columns(&["####", "oo##", "####"], 9.8), "flat floor 0.200 mm");
    refused(&columns(&["#####", "#o.o#", "#####"], 9.8), "flat floor 0.200 mm");
}

#[test]
fn letters_that_stand_on_a_plate_are_refused() {
    refused(&columns(&["ooooo", "o#ooo", "o###o", "ooooo"], 8.0), "flat floor 2.000 mm");
}

#[test]
fn an_engraving_with_sloped_walls_and_no_flat_floor_is_refused() {
    refused(&ring((10.0, 10.0), (3.0, 0.0), Some(5.0)), "closes a hole of that outline");
    refused(&ring((10.0, 10.0), (3.0, 0.0), Some(9.9)), "closes a hole of that outline");
}

#[test]
fn a_corner_in_the_noise_of_the_top_face_is_not_a_floor() {
    judged(&columns(&["#o", "##"], TOP - 0.009)).expect("a corner that is 9 um low");
    refused(&columns(&["#o", "##"], TOP - 0.011), "flat floor 0.011 mm");
}
