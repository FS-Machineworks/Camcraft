//! #5890: a flat face tangent to fillets is pickable on its own. A plate
//! whose two long top edges are rounded: the weld joins top, fillets and
//! side walls (each seam under 40 degrees), so a plain click keeps
//! selecting the whole smooth band (the intended one-click wall, #1808);
//! the Alt pick (`EdgeUnit::Segment`) takes the one flat under the cursor.
//! Provenance: own geometry test, no outside source.
//!
//! Gate map (#5890): covers app::pick::feature_sel, app::pick::feature_pick.

use std::sync::Arc;

use camcraft_app::geometry::{Point3, Triangle};
use camcraft_app::operation::FeatureSel;
use camcraft_app::pick::{EdgeUnit, FeaturePick, PickBody, PickKinds, PickQuery, PickRay, PickTarget, Projection, pick_bodies, selection_of};
use camcraft_app::schema::Location;

const W: f64 = 40.0;
const H: f64 = 10.0;
const D: f64 = 40.0;
const R: f64 = 3.0;

/// Profile in (x, z), counter-clockwise, top corners rounded in `seg`
/// chords of 90/seg degrees.
fn profile(seg: usize) -> Vec<[f64; 2]> {
    let mut p = vec![[0.0, 0.0], [W, 0.0], [W, H - R]];
    for k in 1..seg {
        let a = (k as f64) * std::f64::consts::FRAC_PI_2 / seg as f64;
        p.push([W - R + R * a.cos(), H - R + R * a.sin()]);
    }
    p.push([W - R, H]);
    p.push([R, H]);
    for k in (1..seg).rev() {
        let a = (k as f64) * std::f64::consts::FRAC_PI_2 / seg as f64;
        p.push([R - R * a.cos(), H - R + R * a.sin()]);
    }
    p.push([0.0, H - R]);
    p
}

fn tri(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Triangle {
    Triangle::new(Point3::new(a[0], a[1], a[2]), Point3::new(b[0], b[1], b[2]), Point3::new(c[0], c[1], c[2]))
}

/// The profile extruded along +y, outward winding, flat end caps.
fn plate(seg: usize) -> Vec<Triangle> {
    let p = profile(seg);
    let n = p.len();
    let at = |i: usize, y: f64| [p[i % n][0], y, p[i % n][1]];
    let mut t = Vec::new();
    for i in 0..n {
        t.push(tri(at(i, 0.0), at(i, D), at(i + 1, D)));
        t.push(tri(at(i, 0.0), at(i + 1, D), at(i + 1, 0.0)));
    }
    for k in 1..n - 1 {
        t.push(tri(at(0, 0.0), at(k, 0.0), at(k + 1, 0.0)));
        t.push(tri(at(0, D), at(k + 1, D), at(k, D)));
    }
    t
}

fn body(seg: usize) -> PickBody {
    PickBody::new("plate", Arc::from(plate(seg)), Location::default())
}

fn down(x: f64, y: f64) -> PickQuery {
    PickQuery {
        ray: PickRay { origin: [x, y, 100.0], dir: [0.0, 0.0, -1.0], projection: Projection::Ortho },
        radius: 0.2,
        radius_per_depth: 0.0,
        kinds: PickKinds::FACES,
        through: false,
    }
}

fn pick(b: &PickBody, q: &PickQuery) -> FeaturePick {
    pick_bodies(std::slice::from_ref(b), q).expect("a hit")
}

fn facets_of(b: &PickBody, p: &FeaturePick) -> usize {
    let PickTarget::Face { face, .. } = p.target else { panic!("not a face: {p:?}") };
    b.graph.faces[face as usize].facets.len()
}

fn side(z: f64) -> PickQuery {
    PickQuery {
        ray: PickRay { origin: [200.0, 20.0, z], dir: [-1.0, 0.0, 0.0], projection: Projection::Ortho },
        radius: 0.2,
        radius_per_depth: 0.0,
        kinds: PickKinds::FACES,
        through: false,
    }
}

/// The face the selection names: its facet count and plane normal z.
fn exact(b: &PickBody, sel: &FeatureSel) -> (usize, f64) {
    let FeatureSel::Face(id) = sel else { panic!("not a plain face: {sel:?}") };
    let f = b.graph.features.faces.iter().find(|f| f.id == *id).expect("the face exists");
    (f.facets.len(), f.normal[2])
}

#[test]
fn a_plain_click_on_the_flat_top_keeps_the_welded_band() {
    let b = body(6);
    let p = pick(&b, &down(20.0, 20.0));
    let sel = selection_of(&b.graph, &p, EdgeUnit::Chain);
    assert!(matches!(sel, Some(FeatureSel::Patch(_))), "the smooth band is one click, got {sel:?}");
    assert_eq!(facets_of(&b, &p), 30, "top, two fillets and two walls");
}

#[test]
fn the_alt_pick_takes_the_flat_top_alone() {
    let b = body(6);
    let p = pick(&b, &down(20.0, 20.0));
    let sel = selection_of(&b.graph, &p, EdgeUnit::Segment).expect("a selection");
    let (facets, nz) = exact(&b, &sel);
    assert_eq!(facets, 2, "the top's two triangles, not top + fillets + sides");
    assert!((nz - 1.0).abs() < 1e-9, "a horizontal face, normal z {nz}");
}

#[test]
fn the_alt_pick_takes_a_side_wall_or_one_fillet_strip() {
    let b = body(6);
    let wall = pick(&b, &side(3.0));
    let (facets, nz) = exact(&b, &selection_of(&b.graph, &wall, EdgeUnit::Segment).expect("sel"));
    assert_eq!((facets, nz.abs() < 1e-9), (2, true), "the flat wall alone");
    // On the fillet the Alt pick is one chord, the plain click the band.
    let fillet = pick(&b, &down(W - 1.0, 20.0));
    let (strip, _) = exact(&b, &selection_of(&b.graph, &fillet, EdgeUnit::Segment).expect("sel"));
    assert_eq!(strip, 2, "one chord of the fillet");
    assert!(matches!(selection_of(&b.graph, &fillet, EdgeUnit::Chain), Some(FeatureSel::Patch(_))));
}
