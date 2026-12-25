//! #9038: a whole-model 2D Contour of two bodies starts a ring again in a
//! second depth band. Where no arc of the first band ran in the lane of the
//! ring's Arc transition, the arc is stepped down from the stock's top.
//!
//! Provenance: our own meshes and axial engagement check; no vendor material
//! consulted.
//!
//! Gate map: covers camcraft_motion::machining2d (contour_arc_lane, contour_entry_arc, contour, contour_avoid_emit, contour_whole, contour_avoid_whole).

use camcraft_motion::approach::Approach;
use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::geometry::{Point3, Triangle, slice};
use camcraft_motion::links::{Link, Links};
use camcraft_motion::machining2d::{ContourParams, Lead, Side, contour_whole_bodies, contour_whole_bodies_with_avoid};
use camcraft_motion::tools::ToolGeom;
use camcraft_motion::verify::{AvoidItem, AvoidSpec, Cutter};

const TOP: f64 = 25.0;
const STEP: f64 = 5.0;
const R: f64 = 5.0;
const TOWER_X: f64 = -60.0;

/// Square steps around `(cx, 0)` from Z0 up: `(half width, top Z)`.
fn stepped(cx: f64, steps: &[(f64, f64)]) -> Vec<Triangle> {
    let sq = |h: f64, z: f64| [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point3::new(cx + x, y, z));
    let mut f = Vec::new();
    let mut quad = |p: [Point3; 4]| f.extend([Triangle::new(p[0], p[1], p[2]), Triangle::new(p[0], p[2], p[3])]);
    let b = sq(steps[0].0, 0.0);
    quad([b[0], b[3], b[2], b[1]]);
    let mut z0 = 0.0;
    for (k, &(h, top)) in steps.iter().enumerate() {
        let (lo, hi) = (sq(h, z0), sq(h, top));
        let inner = steps.get(k + 1).map(|&(n, _)| sq(n, top));
        for i in 0..4 {
            let n = (i + 1) % 4;
            quad([lo[i], lo[n], hi[n], hi[i]]);
            if let Some(q) = inner {
                quad([hi[i], hi[n], q[n], q[i]]);
            }
        }
        if inner.is_none() {
            quad(hi);
        }
        z0 = top;
    }
    f
}

fn params(entry: Entry3D, transition: Option<Entry3D>) -> ContourParams {
    ContourParams {
        tool_diameter: 2.0 * R,
        stock_to_leave: 0.0,
        clearance_z: TOP + 10.0,
        retract_z: TOP + 5.0,
        top_z: TOP,
        bottom_z: 0.0,
        stepdown: STEP,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: true,
        side: Side::Outside,
        lead: Lead::Linear { length: 6.0 },
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 5.0,
        tab_height: 1.0,
        entry,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links: Links {
            level: Link::Retract,
            pass: Link::Retract,
            transition,
            approach: Approach { center_cutting: true, ..Approach::DEFAULT },
            ..Links::PLANAR
        },
        picks: Default::default(),
        stock_footprint: None,
        stock_solid: None,
    }
}

/// The two bodies of the issue in the plain emitter, and with a "Do not
/// touch" item far from each cut: a tower of half width `tower`, and a base
/// whose step is at `step_z`.
fn paths(tower: f64, step_z: f64, p: &ContourParams) -> [(&'static str, Toolpath); 2] {
    let mut f = stepped(TOWER_X, &[(tower, TOP)]);
    let n = f.len();
    f.extend(stepped(30.0, &[(20.0, step_z), (10.0, TOP)]));
    let bodies = [0..n, n..f.len()];
    let top = slice::slice(&f, TOP - 1e-3).unwrap();
    let far = AvoidSpec {
        items: vec![AvoidItem { label: "clamp".into(), tris: stepped(200.0, &[(5.0, TOP)]), edges: vec![] }],
        cutter: Cutter::flat(&ToolGeom {
            radius: R,
            nose_radius: 0.0,
            flute_len: 35.0,
            shank_radius: R,
            shank_len: 20.0,
            holder_radius: 10.0,
            holder_len: 20.0,
        }),
        clearance: 1.0,
    };
    let plain = contour_whole_bodies(&top, &f, &bodies, p).unwrap();
    let (avoid, _) = contour_whole_bodies_with_avoid(&top, &f, &bodies, p, &far, &mut Ok).unwrap();
    [("plain", plain), ("avoid", avoid)]
}

/// The deepest bite of the feeds and of the rapids, 0.05 mm inside the tool
/// radius on a 0.4 mm grid, with its place.
fn bites(t: &Toolpath) -> [(f64, String); 2] {
    let (cell, r) = (0.4, R - 0.05);
    let (x0, y0, nx, ny) = (-100.0, -45.0, 420_usize, 225_usize);
    let mut top = vec![TOP; nx * ny];
    let mut worst = [(0.0_f64, String::new()), (0.0_f64, String::new())];
    for m in &t.moves {
        let slot = usize::from(m.kind == MoveKind::Rapid);
        for (a, b) in m.segments3(0.0002) {
            let len = (b.x - a.x).hypot(b.y - a.y).hypot(b.z - a.z);
            let steps = (len / (cell * 0.5)).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let u = s as f64 / steps as f64;
                let (px, py, pz) = (a.x + u * (b.x - a.x), a.y + u * (b.y - a.y), a.z + u * (b.z - a.z));
                if pz >= TOP {
                    continue;
                }
                let span = |c: f64, o: f64, n: usize| (((c - r - o) / cell).floor().max(0.0) as usize)..((((c + r - o) / cell).ceil() as usize).min(n));
                for j in span(py, y0, ny) {
                    for i in span(px, x0, nx) {
                        let (cx, cy) = (x0 + (i as f64 + 0.5) * cell, y0 + (j as f64 + 0.5) * cell);
                        let h = &mut top[j * nx + i];
                        if (cx - px).powi(2) + (cy - py).powi(2) <= r * r && pz < *h {
                            if *h - pz > worst[slot].0 {
                                worst[slot] = (*h - pz, format!("{:?} at ({px:.2}, {py:.2}, {pz:.2})", m.kind));
                            }
                            *h = pz;
                        }
                    }
                }
            }
        }
    }
    worst
}

fn assert_safe(label: &str, t: &Toolpath) {
    let [feed, rapid] = bites(t);
    assert!(feed.0 <= STEP + 1e-3, "{label}: {:.3} mm deep, {}; notes {:?}", feed.0, feed.1, t.notes);
    assert!(rapid.0 <= 1e-3, "{label}: rapid {:.3} mm into stock, {}; notes {:?}", rapid.0, rapid.1, t.notes);
}

/// The planes that the arcs beside the tower end on, in the order of the
/// path. An oblique arc is a run of chords: its last one ends on the plane.
fn tower_arcs(t: &Toolpath) -> Vec<f64> {
    let down = |m: &camcraft_motion::cl::Move| m.kind == MoveKind::Feed && m.from.z > m.to.z + 1e-6;
    let next = t.moves.iter().skip(1).map(Some).chain(std::iter::once(None));
    t.moves.iter().zip(next).filter(|(m, n)| down(m) && m.to.x < -20.0 && !n.is_some_and(down)).map(|(m, _)| m.to.z).collect()
}

/// The row of the issue (9.502 and 9.607 mm deep at a stepdown of 5 mm), and
/// the other steps between the first two levels.
#[test]
fn an_arc_of_a_later_band_steps_down_where_no_arc_opened_its_lane() {
    for step_z in [16.0, 17.0, 18.0, 19.0, 20.0] {
        for tower in [10.0, 11.0] {
            for (word, t) in paths(tower, step_z, &params(Entry3D::Plunge, Some(Entry3D::Arc))) {
                assert_safe(&format!("{word} step Z{step_z} tower {tower}"), &t);
            }
        }
    }
}

/// A lane that an arc of the first band opened gets no extra arc.
#[test]
fn an_open_lane_gets_one_arc_for_each_level() {
    for (entry, step_z) in [(Entry3D::Arc, 18.0), (Entry3D::Arc, 10.0), (Entry3D::Plunge, 15.0), (Entry3D::Plunge, 12.5), (Entry3D::Plunge, 10.0)] {
        for (word, t) in paths(11.0, step_z, &params(entry, Some(Entry3D::Arc))) {
            let label = format!("{word} entry {entry:?} step Z{step_z}");
            assert_safe(&label, &t);
            let arcs = tower_arcs(&t);
            assert_eq!(arcs, [20.0, 15.0, 10.0, 5.0, 0.0], "{label}: {:?}", t.notes);
        }
    }
}

/// The controls of the issue: no other transition has the lane.
#[test]
fn the_other_transitions_keep_one_stepdown() {
    for transition in [None, Some(Entry3D::Plunge), Some(Entry3D::Ramp), Some(Entry3D::Helix)] {
        for (word, t) in paths(10.0, 18.0, &params(Entry3D::Plunge, transition)) {
            assert_safe(&format!("{word} {transition:?}"), &t);
        }
    }
}
