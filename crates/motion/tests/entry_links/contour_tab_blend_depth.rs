//! #8471: with tabs and Blend turns no feed of a 2D Contour cuts deeper than
//! the stepdown. The levels above the tabs round the inside corners, so stock
//! stands there; the ride over a tab and the tabbed levels used to run into
//! the sharp corner through all of it.
//!
//! Each case measures the axial engagement of each feed on the height grid
//! of `contour_tab_lead_depth`.
//!
//! Gate map (#8471): covers camcraft_motion::machining2d (tab_round, contour).
//! Provenance: the input of issue #8471, our own test; no vendor material.

use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::geometry::{Point3, Triangle};
use camcraft_motion::links::Link;
use camcraft_motion::machining2d::{ContourParams, Lead, Side, contour, contour_avoid};
use camcraft_motion::tools::ToolGeom;
use camcraft_motion::verify::{AvoidItem, AvoidSpec, Cutter};

use super::contour_tab_lead_depth::{R, STEPDOWN, TOP, deepest, params, region};

fn shape(c: &[(f64, f64)]) -> Region {
    Region::new(vec![Loop::new(c.iter().map(|&(x, y)| Point2::new(x, y)).collect()).unwrap()]).unwrap()
}

/// The input of the issue: Inside a square, a Tangential lead of 8 mm.
fn blended() -> ContourParams {
    ContourParams { blend_turns: true, lead: Lead::Tangential { radius: 8.0 }, ..params() }
}

fn read(t: &Toolpath, what: &str, bad: &mut Vec<String>) {
    let (d, k) = deepest(t);
    if d > STEPDOWN + 1e-6 {
        bad.push(format!("{what}: move {k} of {} cuts {d:.3} mm: {:?}", t.moves.len(), t.moves[k]));
    }
}

#[test]
fn the_input_of_the_issue_has_no_feed_deeper_than_the_stepdown() {
    let t = contour(&region(false), &blended()).expect("the input of the issue");
    let mut bad = Vec::new();
    read(&t, "the issue", &mut bad);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // It is still a tabbed contour with round corners: the bottom level is
    // cut, the tool rides over the tabs, and each level has its corner arcs.
    let flat = |z: f64| t.moves.iter().filter(move |m| m.kind == MoveKind::Feed && m.from.z == z && m.to.z == z);
    let rounds = |z: f64| flat(z).filter(|m| m.arc.is_some()).count();
    assert!(flat(21.5).count() > 0 && flat(27.55).count() > 0, "the bottom level and the rides");
    assert!(rounds(TOP - STEPDOWN) >= 4, "a whole level rounds its four corners: {}", rounds(TOP - STEPDOWN));
}

#[test]
fn no_feed_of_a_blended_tabbed_contour_cuts_deeper_than_the_stepdown() {
    let shapes = [
        ("square", shape(&[(0.0, 0.0), (60.0, 0.0), (60.0, 60.0), (0.0, 60.0)])),
        ("hole", region(true)),
        ("L", shape(&[(0.0, 0.0), (60.0, 0.0), (60.0, 25.0), (25.0, 25.0), (25.0, 60.0), (0.0, 60.0)])),
        ("bar", shape(&[(0.0, 0.0), (60.0, 0.0), (60.0, 15.0), (0.0, 15.0)])),
        ("U", shape(&[(0.0, 0.0), (60.0, 0.0), (60.0, 60.0), (40.0, 60.0), (40.0, 20.0), (20.0, 20.0), (20.0, 60.0), (0.0, 60.0)])),
    ];
    let leads = [Lead::None, Lead::Linear { length: 5.0 }, Lead::Arc { radius: 3.0 }, Lead::Tangential { radius: 8.0 }];
    let (mut bad, mut cut) = (Vec::new(), 0);
    for (name, region) in &shapes {
        for lead in leads {
            for side in [Side::Inside, Side::Outside] {
                for (climb, level) in [(true, Link::Auto), (true, Link::KeepDown), (false, Link::Clearance), (false, Link::KeepDown)] {
                    for radius in [None, Some(1.0)] {
                        let mut p = ContourParams { lead, side, climb, blend_radius: radius, ..blended() };
                        p.links.level = level;
                        // A shape too narrow for its tabs is refused by name.
                        let Ok(t) = contour(region, &p) else { continue };
                        cut += 1;
                        read(&t, &format!("{name} {lead:?} {side:?} climb={climb} {level:?} radius={radius:?}"), &mut bad);
                    }
                }
            }
        }
    }
    assert!(cut >= 240, "most of the 320 inputs are cut: {cut}");
    assert!(bad.is_empty(), "{} of {cut} inputs\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn a_protected_part_away_from_the_ring_changes_nothing() {
    // The "Do not touch" emitter takes its own copy of the level loop.
    let tri = Triangle::new(Point3::new(200.0, 200.0, 0.0), Point3::new(210.0, 200.0, 0.0), Point3::new(200.0, 210.0, 10.0));
    let cutter = Cutter::flat(&ToolGeom { radius: R, nose_radius: 0.0, flute_len: 25.0, shank_radius: R, shank_len: 30.0, holder_radius: 14.0, holder_len: 20.0 });
    let spec = AvoidSpec { items: vec![AvoidItem { label: "far block".into(), tris: vec![tri], edges: vec![] }], cutter, clearance: 1.0 };
    let mut bad = Vec::new();
    for hole in [false, true] {
        for level in [Link::Clearance, Link::KeepDown] {
            let mut p = blended();
            p.links.level = level;
            let t = contour_avoid(&region(hole), &p, &spec).expect("far from the ring");
            read(&t, &format!("hole={hole} {level:?}"), &mut bad);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
