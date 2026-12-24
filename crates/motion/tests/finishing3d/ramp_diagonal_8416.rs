//! #8416: 3D Finish Ramp must not certify a diagonal link that cuts into
//! the part up to `tolerance` below the surface. On a 20 x 14 x 2 mm plate
//! with a 1 mm ridge (20-degree sides) along X, a 6.35 mm ball at stepover
//! 1.1 and tolerance 0.05 previously accepted diagonal links crossing the
//! crest 0.02-0.03 mm into the ridge. Every feed move must stay clear of
//! every facet (falling back to the hop where the diagonal would dip).
//!
//! Provenance: the issue's own ridge geometry; no vendor material.

use camcraft_motion::cl::MoveKind;
use camcraft_motion::finishing3d::{parallel, Finish3DParams, FinishPattern, GapLink};
use camcraft_motion::geometry::{Point3, Triangle};
use camcraft_motion::stock_sim::dist_seg_tri;

const D: f64 = 6.35;
const R: f64 = D * 0.5;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// A 20 x 14 x 2 mm plate with a 1 mm high ridge (20-degree sides) along X,
/// crest at `y = crest`, closed and outward-oriented.
fn ridge_plate(crest: f64) -> Vec<Triangle> {
    let half = 1.0 / 20.0_f64.to_radians().tan();
    let prof = [
        (0.0, 0.0),
        (14.0, 0.0),
        (14.0, 2.0),
        (crest + half, 2.0),
        (crest, 3.0),
        (crest - half, 2.0),
        (0.0, 2.0),
    ];
    let mut tris = Vec::new();
    // Side walls along X = 0..20.
    for i in 0..prof.len() {
        let (y0, z0) = prof[i];
        let (y1, z1) = prof[(i + 1) % prof.len()];
        let (a, b, c, d) = (p3(0.0, y0, z0), p3(0.0, y1, z1), p3(20.0, y1, z1), p3(20.0, y0, z0));
        tris.push(Triangle::new(a, b, c));
        tris.push(Triangle::new(a, c, d));
    }
    // End caps: split into the base rectangle (y 0..14, z 0..2) and the ridge triangle.
    let cap_tris = [
        ((0.0, 0.0), (14.0, 0.0), (14.0, 2.0)),
        ((0.0, 0.0), (14.0, 2.0), (0.0, 2.0)),
        ((crest - half, 2.0), (crest + half, 2.0), (crest, 3.0)),
    ];
    for (a, b, c) in cap_tris {
        tris.push(Triangle::new(p3(20.0, a.0, a.1), p3(20.0, b.0, b.1), p3(20.0, c.0, c.1)));
        tris.push(Triangle::new(p3(0.0, a.0, a.1), p3(0.0, c.0, c.1), p3(0.0, b.0, b.1)));
    }
    tris
}

fn ramp_params(tolerance: f64) -> Finish3DParams {
    Finish3DParams {
        gap_link: GapLink::Jump,
        pattern: FinishPattern::Ramp,
        stepover: Some(1.1),
        tool_diameter: D,
        tolerance,
        chord_tolerance: None,
        clearance_z: 10.0,
        retract_z: Some(8.0),
        top_z: 3.0,
        bottom_z: 0.0,
        feed: 1500.0,
        plunge_feed: 300.0,
        climb: true,
        ramp: true,
        min_step: None,
        ramp_angle: 45.0,
        entry_ramp: true,
        steep_stepover: None,
        pencil_reference: None,
        waterlines: false,
    }
}

#[test]
fn ramp_diagonal_links_never_cut_into_the_ridge_below_the_surface() {
    for crest in [6.9, 7.4] {
        let mesh = ridge_plate(crest);
        let path = parallel(&mesh, &ramp_params(0.05)).expect("ramp path generates");
        let mut worst_dip = 0.0_f64;
        let mut worst_move = None;
        for (i, m) in path.moves.iter().enumerate() {
            if m.kind != MoveKind::Feed {
                continue;
            }
            let a = p3(m.from.x, m.from.y, m.from.z + R);
            let b = p3(m.to.x, m.to.y, m.to.z + R);
            for t in &mesh {
                let dip = R - dist_seg_tri(a, b, t);
                if dip > worst_dip {
                    worst_dip = dip;
                    worst_move = Some((i, m.from, m.to));
                }
            }
        }
        // Before #8416, diagonal links dipped 0.02-0.03 mm into the ridge.
        // Allow only micron-scale chord/lattice tolerance on cutting rows (well under 0.005 mm).
        assert!(
            worst_dip < 0.005,
            "crest {crest}: feed move dipped {worst_dip:.5} mm into the ridge at {worst_move:?}"
        );
    }
}
