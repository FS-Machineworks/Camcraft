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

use super::contour_tab_lead_depth::{R, STEPDOWN, TOP, deepest, deepest_at, params, region};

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

/// A plate `w` wide and 60 mm high; its lower side is an arc of radius `r`
/// that bows out, as chords that stand 0.005 mm off it.
fn bowed(w: f64, r: f64) -> Region {
    let half = (w * 0.5 / r).asin();
    let n = (2.0 * half / (8.0 * 0.005 / r).sqrt()).ceil() as usize;
    let cy = r * half.cos();
    let mut c: Vec<(f64, f64)> = (0..=n)
        .map(|i| -half + 2.0 * half * i as f64 / n as f64)
        .map(|a| (w * 0.5 + r * a.sin(), cy - r * a.cos()))
        .collect();
    c.extend([(w, 60.0), (0.0, 60.0)]);
    shape(&c)
}

#[test]
fn a_wall_with_a_large_radius_keeps_its_arcs() {
    // The rounded ring once had a point each 0.05 mm on such a wall: too
    // flat for the arc fit of the cut, so it posted thousands of lines.
    let mut bad = Vec::new();
    for (w, r) in [(100.0, 130.0), (100.0, 200.0), (100.0, 400.0), (180.0, 200.0), (300.0, 500.0)] {
        for tolerance in [0.01, 0.05] {
            for (side, climb) in [(Side::Inside, true), (Side::Inside, false), (Side::Outside, true)] {
                let p = ContourParams { tab_count: 4, side, climb, tolerance, lead: Lead::None, ..blended() };
                let level = |p: &ContourParams| -> (usize, usize, usize) {
                    let t = contour(&bowed(w, r), p).expect("a bowed plate");
                    let flat: Vec<_> = t.moves.iter().filter(|m| m.kind == MoveKind::Feed && m.from.z == m.to.z).collect();
                    let len = |m: &camcraft_motion::cl::Move| (m.to.x - m.from.x).hypot(m.to.y - m.from.y);
                    let wall = flat.iter().filter(|m| m.arc.as_ref().is_some_and(|a| (a.center.x - m.from.x).hypot(a.center.y - m.from.y) > 0.8 * r));
                    (flat.len(), flat.iter().filter(|m| m.arc.is_none() && len(m) < 0.2).count(), wall.count())
                };
                let (all, short, wall) = level(&p);
                let (all0, short0, wall0) = level(&ContourParams { blend_turns: false, ..p.clone() });
                // On each of the five levels: some pieces more for the four
                // corners. A wall arc can take a part of one small corner
                // arc, whose rest is then at most four short lines.
                if all > all0 + 40 || short > short0 + 20 || wall < 5 || wall0 < 5 {
                    bad.push(format!("w={w} R{r} tol={tolerance} {side:?} climb={climb}: {all} feeds, {short} short, {wall} wall arcs; sharp corners: {all0}, {short0}, {wall0}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn no_feed_along_a_curved_wall_cuts_deeper_than_the_stepdown() {
    let disc = |n: usize| (0..=n).map(move |i| std::f64::consts::PI * i as f64 / n as f64).map(|a| (30.0 + 30.0 * a.cos(), 15.0 + 30.0 * a.sin()));
    let shapes = [("half disc", shape(&disc(90).collect::<Vec<_>>())), ("bow R130", bowed(60.0, 130.0)), ("bow R40", bowed(60.0, 40.0))];
    let (mut bad, mut cut) = (Vec::new(), 0);
    for (name, region) in &shapes {
        for lead in [Lead::None, Lead::Tangential { radius: 8.0 }] {
            for climb in [true, false] {
                for radius in [None, Some(0.2), Some(3.0)] {
                    let p = ContourParams { lead, climb, blend_radius: radius, ..blended() };
                    let Ok(t) = contour(region, &p) else { continue };
                    cut += 1;
                    let (d, k) = deepest_at(&t, R - 0.02, R - 0.05);
                    if d > STEPDOWN + 1e-6 {
                        bad.push(format!("{name} {lead:?} climb={climb} radius={radius:?}: move {k} cuts {d:.3} mm"));
                    }
                }
            }
        }
    }
    assert!(cut >= 30, "most of the 36 inputs are cut: {cut}");
    assert!(bad.is_empty(), "{} of {cut} inputs\n{}", bad.len(), bad.join("\n"));
}
