//! #5890: a flat face tangent to fillets is pickable on its own. A plate
//! whose two long top edges are rounded: the weld joins top, fillets and
//! side walls (each seam under 40 degrees), and a click on the flat top
//! used to select the whole smooth band. Provenance: own geometry test,
//! no outside source.
//!
//! Gate map (#5890): covers app::pick::feature_graph, app::pick::feature_pick,
//! geometry::feature (patches, patch_rings).

use std::sync::Arc;

use camcraft_app::geometry::feature::{features_of_facets, patch_rings, patches};
use camcraft_app::geometry::{Point3, Triangle};
use camcraft_app::operation::FeatureSel;
use camcraft_app::pick::{PickBody, PickKinds, PickQuery, PickRay, PickTarget, Projection, pick_bodies};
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

fn pick_face(b: &PickBody, q: &PickQuery) -> (Vec<u32>, Option<FeatureSel>) {
    let pick = pick_bodies(std::slice::from_ref(b), q).expect("a hit");
    let PickTarget::Face { face, sel, .. } = pick.target else { panic!("not a face: {pick:?}") };
    (b.graph.faces[face as usize].facets.clone(), sel)
}

#[test]
fn flat_top_between_fillets_is_picked_alone() {
    let b = body(6);
    let (facets, sel) = pick_face(&b, &down(20.0, 20.0));
    assert!(matches!(sel, Some(FeatureSel::Face(_))), "the flat top is a plain Face, got {sel:?}");
    // Only the top's two triangles: every facet lies at z = H.
    assert_eq!(facets.len(), 2, "the top alone, not top + fillets + sides");
}

#[test]
fn a_fillet_still_picks_as_one_smooth_patch() {
    let b = body(6);
    // On the right fillet (x between W-R and W): the six chords.
    let (facets, sel) = pick_face(&b, &down(W - 1.0, 20.0));
    assert!(matches!(sel, Some(FeatureSel::Patch(_))), "a fillet keeps its patch, got {sel:?}");
    assert_eq!(facets.len(), 12, "six chords, two triangles each");
}

#[test]
fn the_side_wall_is_its_own_face_and_patches_hold_only_curved_strips() {
    let b = body(6);
    let side = PickQuery {
        ray: PickRay { origin: [200.0, 20.0, 3.0], dir: [-1.0, 0.0, 0.0], projection: Projection::Ortho },
        radius: 0.2,
        radius_per_depth: 0.0,
        kinds: PickKinds::FACES,
        through: false,
    };
    let (facets, sel) = pick_face(&b, &side);
    assert!(matches!(sel, Some(FeatureSel::Face(_))), "a flat wall is a plain Face, got {sel:?}");
    assert_eq!(facets.len(), 2);
    let f = features_of_facets(&plate(6));
    let ps = patches(&f);
    assert_eq!(ps.len(), 2, "one patch for each fillet: {ps:?}");
    assert!(ps.iter().all(|p| p.faces.len() == 6), "six strips each");
    for p in &ps {
        assert!(patch_rings(&f, p.id).is_some());
    }
}
