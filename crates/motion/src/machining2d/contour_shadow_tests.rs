//! Pinning tests for `ShadowIndex` and `contour_depth` (#6452): exact
//! equivalence against `slice::shadow_above` + `clear_of` (overhangs,
//! straddling facets, vertical walls, sub-micron slivers, large spanning
//! triangles, non-finite inputs) and bounded work on a multi-thousand-facet
//! filleted overhang mesh.
//!
//! Provenance: synthetic geometric test fixtures only; no external data.

use super::*;
use crate::geometry::slice::shadow_above;

fn tri(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Triangle {
    Triangle {
        a: Point3::new(a[0], a[1], a[2]),
        b: Point3::new(b[0], b[1], b[2]),
        c: Point3::new(c[0], c[1], c[2]),
    }
}

/// Build a closed triangular prism / box `[x0, x1] x [y0, y1] x [z0, z1]` with
/// outward normals.
fn closed_box(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Vec<Triangle> {
    let p = [
        [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0],
        [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1],
    ];
    vec![
        // Bottom (n = -Z, down-facing)
        tri(p[0], p[3], p[2]), tri(p[0], p[2], p[1]),
        // Top (n = +Z, up-facing)
        tri(p[4], p[5], p[6]), tri(p[4], p[6], p[7]),
        // -Y wall
        tri(p[0], p[1], p[5]), tri(p[0], p[5], p[4]),
        // +Y wall
        tri(p[2], p[3], p[7]), tri(p[2], p[7], p[6]),
        // -X wall
        tri(p[3], p[0], p[4]), tri(p[3], p[4], p[7]),
        // +X wall
        tri(p[1], p[2], p[6]), tri(p[1], p[6], p[5]),
    ]
}

/// Build a watertight closed T-shaped solid extruded along X in `[0, 60]`
/// subdivided into `n_u` X-slices, with a stem `y in [0, 40], z in [0, 30]`
/// and a curved overhanging underside `y in [40, 56], z in [16, 26]` split
/// into `n_v` steps (`2 * n_u * n_v` down-facing triangles across `n_v`
/// distinct Z vertex heights).
fn filleted_overhang_mesh(n_u: usize, n_v: usize) -> Vec<Triangle> {
    // Closed CCW profile in the (Y, Z) plane:
    // (0, 0) -> (40, 0) -> (40, 16) -> curved underside to (56, 26) -> (56, 30) -> (0, 30)
    let mut prof: Vec<(f64, f64)> = Vec::with_capacity(n_v + 5);
    prof.push((0.0, 0.0));
    prof.push((40.0, 0.0));
    for iv in 0..=n_v {
        let t = iv as f64 / n_v as f64;
        let y = 40.0 + 16.0 * t;
        let z = 16.0 + 10.0 * (1.0 - (1.0 - t * t).sqrt());
        prof.push((y, z));
    }
    prof.push((56.0, 30.0));
    prof.push((0.0, 30.0));

    let m = prof.len();
    let mut tris = Vec::new();
    // Extrude along X in n_u strips (outward normal = (0, dz, -dy) when walking CCW in YZ).
    for iu in 0..n_u {
        let x0 = 60.0 * (iu as f64 / n_u as f64);
        let x1 = 60.0 * ((iu + 1) as f64 / n_u as f64);
        for j in 0..m {
            let (y0, z0) = prof[j];
            let (y1, z1) = prof[(j + 1) % m];
            tris.push(tri([x0, y0, z0], [x1, y0, z0], [x1, y1, z1]));
            tris.push(tri([x0, y0, z0], [x1, y1, z1], [x0, y1, z1]));
        }
    }
    // Watertight end caps at x = 0 (-X normal) and x = 60 (+X normal) via interior star point (20, 22).
    let (cy, cz) = (20.0, 22.0);
    for j in 0..m {
        let (y0, z0) = prof[j];
        let (y1, z1) = prof[(j + 1) % m];
        tris.push(tri([0.0, cy, cz], [0.0, y1, z1], [0.0, y0, z0]));
        tris.push(tri([60.0, cy, cz], [60.0, y0, z0], [60.0, y1, z1]));
    }
    tris
}

#[test]
fn shadow_index_matches_shadow_above_across_heights_straddles_and_slivers() {
    let mut facets = filleted_overhang_mesh(12, 8);
    // Add a large spanning down-facing triangle (exercises `large` overflow list)
    facets.push(tri([-20.0, -20.0, 28.0], [-20.0, 80.0, 28.0], [80.0, 80.0, 28.0]));
    // Add a sub-nanometer down-facing sliver (must be dropped just like Loop::convex_hull)
    facets.push(tri([100.0, 100.0, 20.0], [100.0, 110.0, 20.0], [100.0 + 1e-8, 105.0, 20.0]));

    let mut idx = ShadowIndex::new(&facets);
    let heights = [5.0, 15.999999, 16.0, 18.5, 22.0, 26.0, 28.0, 31.0];
    let radii = [0.0, 1.5, 6.0];
    let probe_pts = [
        Point2::new(30.0, 48.0),   // directly under curved overhang
        Point2::new(30.0, 58.0),   // 2 mm outside overhang
        Point2::new(30.0, 65.0),   // 9 mm outside overhang
        Point2::new(-25.0, -25.0), // outside large spanning triangle
        Point2::new(100.0, 105.0), // right on sub-nanometer sliver (must stay clear)
        Point2::new(150.0, 150.0), // far away
    ];

    for &z in &heights {
        let ref_region = shadow_above(&facets, z).expect("shadow_above");
        for &r in &radii {
            let need2 = r * r;
            for &p in &probe_pts {
                let want = super::super::clear_of(&ref_region, &[p], need2);
                let got = idx.clear(&[p], z, r);
                assert_eq!(
                    got, want,
                    "mismatch at z={z}, r={r}, p=({}, {}): got={got}, want={want}",
                    p.x, p.y
                );
            }
        }
    }
}

#[test]
fn shadow_index_fails_closed_on_non_finite_inputs() {
    let facets = closed_box(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let mut idx = ShadowIndex::new(&facets);
    let p = [Point2::new(20.0, 20.0)];
    assert!(!idx.clear(&p, f64::NAN, 1.0));
    assert!(!idx.clear(&p, f64::INFINITY, 1.0));
    assert!(!idx.clear(&p, 5.0, f64::NAN));
    assert!(!idx.clear(&[Point2::new(f64::NAN, 0.0)], 5.0, 1.0));
}

#[test]
fn dense_filleted_overhang_ladder_is_fast_and_stops_at_overhang_floor() {
    // 2,400 down-facing triangles across 40 distinct vertex Z heights.
    // On the old per-height Clipper2 shadow_above implementation, probing all
    // 40 flank heights takes tens of seconds; ShadowIndex completes in well
    // under 1 s even in debug builds.
    let facets = filleted_overhang_mesh(30, 40);
    // Outer ring at y = 45 (passes under the overhang canopy y in [40, 56], z in [16, 26])
    let ring = vec![
        Point2::new(5.0, 45.0),
        Point2::new(55.0, 45.0),
        Point2::new(55.0, 65.0),
        Point2::new(5.0, 65.0),
        Point2::new(5.0, 45.0),
    ];
    let zs: Vec<f64> = (0..12).map(|k| 28.0 - 2.0 * k as f64).collect();
    let mut notes = Vec::new();
    let t0 = std::time::Instant::now();
    let lad = super::super::ladder(&[ring], &facets, &[], &zs, 30.0, 3.0, 0.0, &mut notes);
    let elapsed = t0.elapsed();

    assert!(lad.unread[0].is_none(), "readable mesh must not fail closed");
    assert!(
        lad.ring(0).iter().all(|&z| z > 15.5),
        "ring under overhang must stop above the overhang underside (got {:?})",
        lad.ring(0)
    );
    assert!(
        elapsed.as_secs_f64() < 5.0,
        "ShadowIndex depth ladder should finish in < 5 s even in debug (took {:.2} s)",
        elapsed.as_secs_f64()
    );
}

#[test]
fn indexed_section_matches_clear_of_on_dense_holed_region() {
    use crate::geo2d::{Loop, Region};
    // 180-segment outer circle (R=40), 90-segment hole (R=20), 60-segment island (R=6)
    let circle = |r: f64, n: usize, cw: bool| -> Loop {
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64) / (n as f64);
            let a = if cw { -a } else { a };
            pts.push(Point2::new(r * a.cos(), r * a.sin()));
        }
        Loop::new(pts).expect("circle loop")
    };
    let region = Region::new(vec![
        circle(40.0, 180, false),
        circle(20.0, 90, true),
        circle(6.0, 60, false),
    ])
    .expect("holed region");
    let indexed = super::super::IndexedSection::new(region.clone());

    for &need in &[0.0, 2.0, 5.0] {
        let need2 = need * need;
        for ix in -10..=10 {
            for iy in -10..=10 {
                let p = Point2::new(ix as f64 * 4.8, iy as f64 * 4.8);
                let want = super::super::clear_of(&region, &[p], need2);
                let got = indexed.clear(&[p], need, need2);
                assert_eq!(got, want, "section mismatch at need={need}, p=({}, {})", p.x, p.y);
            }
        }
    }
    assert!(!indexed.clear(&[Point2::new(f64::NAN, 0.0)], 1.0, 1.0));
}
