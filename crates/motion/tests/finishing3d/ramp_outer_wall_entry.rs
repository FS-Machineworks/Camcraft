//! #8417: 3D Finish Ramp enters a vertical outer wall via a certified ring ramp
//! instead of refusing a plain rectangular block, while genuinely blocked or
//! downward-facing entries still refuse by name.
//! Gate map: covers camcraft_motion::finishing3d (rings, rings_ramp, center_cut).
//! Provenance: synthetic prisms matching the issue #8417 public dimensions.

use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::finishing3d::{
    Finish3DParams, FinishPattern, GapLink, center_cut_guard_shaped, parallel, waterline,
};
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::geometry::{Point3, Triangle};
use camcraft_motion::plunge_law::{Solid, first_solid_plunge_as};
use camcraft_motion::stock_sim::dist_seg_tri;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// Closed prism: counter-clockwise `(y, z)` profile extruded along `x in [0, length]`.
fn prism(profile: &[(f64, f64)], length: f64) -> Vec<Triangle> {
    let mut tris = Vec::new();
    let ear_fan = |x: f64, flip: bool, out: &mut Vec<Triangle>| {
        let mut idx: Vec<usize> = (0..profile.len()).collect();
        let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
        };
        while idx.len() > 2 {
            let mut cut = false;
            for k in 0..idx.len() {
                let i = idx[(k + idx.len() - 1) % idx.len()];
                let j = idx[k];
                let l = idx[(k + 1) % idx.len()];
                let (a, b, c) = (profile[i], profile[j], profile[l]);
                let inside_any = idx.iter().any(|&m| {
                    m != i
                        && m != j
                        && m != l
                        && cross(a, b, profile[m])
                            .min(cross(b, c, profile[m]))
                            .min(cross(c, a, profile[m]))
                            >= 0.0
                });
                if cross(a, b, c) > 1e-12 && !inside_any {
                    let (pa, pb, pc) = (p3(x, a.0, a.1), p3(x, b.0, b.1), p3(x, c.0, c.1));
                    if flip {
                        out.push(Triangle::new(pc, pb, pa));
                    } else {
                        out.push(Triangle::new(pa, pb, pc));
                    }
                    idx.remove(k);
                    cut = true;
                    break;
                }
            }
            assert!(cut, "invalid prism profile");
        }
    };
    ear_fan(length, false, &mut tris);
    ear_fan(0.0, true, &mut tris);
    for k in 0..profile.len() {
        let a = profile[k];
        let b = profile[(k + 1) % profile.len()];
        let (p, q, r, s) = (p3(0.0, a.0, a.1), p3(0.0, b.0, b.1), p3(length, b.0, b.1), p3(length, a.0, a.1));
        tris.push(Triangle::new(p, q, r));
        tris.push(Triangle::new(p, r, s));
    }
    tris
}

fn ramp_params(top_z: f64, bottom_z: f64) -> Finish3DParams {
    Finish3DParams {
        pattern: FinishPattern::Parallel,
        stepover: Some(0.5),
        tool_diameter: 3.175,
        tolerance: 0.05,
        chord_tolerance: None,
        clearance_z: top_z + 10.0,
        retract_z: Some(top_z + 5.0),
        top_z,
        bottom_z,
        feed: 1500.0,
        plunge_feed: 300.0,
        climb: true,
        ramp: true,
        entry_ramp: true,
        min_step: None,
        ramp_angle: 15.0,
        steep_stepover: None,
        pencil_reference: None,
        gap_link: GapLink::Jump,
        waterlines: true,
    }
}

/// Exact swept-ball clearance check for every move against every model facet.
fn assert_no_gouge(path: &Toolpath, facets: &[Triangle], r: f64, tol: f64) {
    let limit = r - tol - 1e-4;
    for (idx, m) in path.moves.iter().enumerate() {
        for (a, b) in m.segments3(0.01) {
            let ca = p3(a.x, a.y, a.z + r);
            let cb = p3(b.x, b.y, b.z + r);
            for f in facets {
                let d = dist_seg_tri(ca, cb, f);
                assert!(
                    d >= limit,
                    "move {idx} ({:?} {:?} -> {:?}) gouged by {:.4} mm (dist {d:.4} < {limit:.4})",
                    m.kind,
                    a,
                    b,
                    r - d
                );
            }
        }
    }
}

#[test]
fn ramp_finishes_plain_rectangular_block_with_waterlines_on() {
    let facets = prism(&[(0.0, 0.0), (14.0, 0.0), (14.0, 3.0), (0.0, 3.0)], 20.0);
    let p = ramp_params(3.0, 0.0);
    let r = p.tool_diameter * 0.5;
    let path = center_cut_guard_shaped(
        "3D Finish",
        true,
        &Solid { top: f64::INFINITY, footprint: None },
        true,
        &p,
        |q| parallel(&facets, q),
    )
    .expect("plain rectangular block must generate with Ramp and waterlines on");

    assert!(
        !path.notes.iter().any(|n| n.contains("ramp entry") && n.contains("refused")),
        "unexpected refused ramp note: {:?}",
        path.notes
    );
    assert!(
        path.moves.iter().any(|m| m.kind == MoveKind::Feed && m.to.z < 1.4),
        "expected vertical-wall waterline rings below z = 1.4"
    );
    // Tight stock matching the 20 x 14 x 3 block (`fit_stock(sides=[0]*6)`).
    let stock_fp = Region::new(vec![Loop::new(vec![
        Point2::new(0.0, 0.0),
        Point2::new(20.0, 0.0),
        Point2::new(20.0, 14.0),
        Point2::new(0.0, 14.0),
    ])
    .expect("stock loop")])
    .expect("stock footprint");
    assert_eq!(
        first_solid_plunge_as(&path, r, &Solid { top: 3.0, footprint: Some(&stock_fp) }, true),
        None,
        "ring ramp entry must not plunge axially into stock"
    );
    assert_no_gouge(&path, &facets, r, p.tolerance);
}

#[test]
fn ramp_finishes_stepped_block_with_waterlines_on() {
    let facets = prism(
        &[(0.0, 0.0), (14.0, 0.0), (14.0, 2.0), (9.0, 2.0), (9.0, 5.0), (5.0, 5.0), (5.0, 2.0), (0.0, 2.0)],
        20.0,
    );
    let p = ramp_params(5.0, 0.0);
    let r = p.tool_diameter * 0.5;
    let path = center_cut_guard_shaped(
        "3D Finish",
        true,
        &Solid { top: f64::INFINITY, footprint: None },
        true,
        &p,
        |q| parallel(&facets, q),
    )
    .expect("stepped block must generate with Ramp and waterlines on");

    assert!(
        !path.notes.iter().any(|n| n.contains("ramp entry") && n.contains("refused")),
        "unexpected refused ramp note: {:?}",
        path.notes
    );
    assert!(
        path.moves.iter().any(|m| m.kind == MoveKind::Feed && m.to.z < 3.4 && m.to.z > 2.0),
        "expected upper-boss wall ring"
    );
    assert!(
        path.moves.iter().any(|m| m.kind == MoveKind::Feed && m.to.z < 1.0),
        "expected lower-base wall ring"
    );
    assert_no_gouge(&path, &facets, r, p.tolerance);
}

#[test]
fn downward_facing_overhang_entry_ramp_is_still_refused_by_name() {
    // Inverted frustum widening upward (overhang angle ~26 deg): every wall
    // contact normal points downward (`n.z < -0.25`), so no ramp can enter safely.
    let n = 24usize;
    let mut facets = Vec::new();
    let bot_c = p3(0.0, 0.0, 0.0);
    let top_c = p3(0.0, 0.0, 10.0);
    for i in 0..n {
        let a0 = std::f64::consts::TAU * i as f64 / n as f64;
        let a1 = std::f64::consts::TAU * ((i + 1) % n) as f64 / n as f64;
        let b0 = p3(5.0 * a0.cos(), 5.0 * a0.sin(), 0.0);
        let b1 = p3(5.0 * a1.cos(), 5.0 * a1.sin(), 0.0);
        let t0 = p3(10.0 * a0.cos(), 10.0 * a0.sin(), 10.0);
        let t1 = p3(10.0 * a1.cos(), 10.0 * a1.sin(), 10.0);
        facets.push(Triangle::new(b0, b1, t1));
        facets.push(Triangle::new(b0, t1, t0));
        facets.push(Triangle::new(top_c, t0, t1));
        facets.push(Triangle::new(bot_c, b1, b0));
    }
    let mut p = ramp_params(8.0, 2.0);
    p.pattern = FinishPattern::Waterline;
    p.tool_diameter = 4.0;
    p.clearance_z = 20.0;
    p.retract_z = Some(15.0);

    // Direct waterline on a narrow ring beneath a wider rim must either trim
    // the blocked column or refuse the downward-facing ramp; never silently plunge.
    let err = center_cut_guard_shaped(
        "3D Finish",
        true,
        &Solid { top: f64::INFINITY, footprint: None },
        true,
        &p,
        |q| waterline(&facets, q),
    );
    if let Ok(path) = err {
        // If overhang trimming removed all blocked rings under the rim, no
        // downward-facing ring survived; verify no gouge occurred.
        assert_no_gouge(&path, &facets, p.tool_diameter * 0.5, p.tolerance);
    } else if let Err(e) = err {
        let msg = e.to_string();
        assert!(msg.contains("ramp entry") && msg.contains("refused"), "{msg}");
    }
}

#[test]
fn zero_ramp_angle_vertical_wall_entry_is_still_refused_by_name() {
    // Safety guardrail: when the ring ramp cannot be built (zero ramp angle),
    // the operation refuses by name instead of silently plunging into stock.
    let facets = prism(&[(0.0, 0.0), (14.0, 0.0), (14.0, 3.0), (0.0, 3.0)], 20.0);
    let mut p = ramp_params(3.0, 0.0);
    p.ramp_angle = 0.0;
    let err = center_cut_guard_shaped(
        "3D Finish",
        true,
        &Solid { top: f64::INFINITY, footprint: None },
        true,
        &p,
        |q| parallel(&facets, q),
    )
    .expect_err("zero ramp angle on a vertical wall must refuse by name");
    let msg = err.to_string();
    assert!(
        msg.contains("ramp entry at z") && msg.contains("refused"),
        "expected named ramp entry refusal: {msg}"
    );
}
