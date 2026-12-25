//! #8810 baseline reproduction and pins: inside 2D Contour bore-side
//! stand-in axial dives and island-pocket entries with carried stock above
//! the retract plane never rapid through uncut carried stock.
//! Provenance: height-grid stock verification matching #8398 / #8529;
//! no vendor material consulted.
//!
//! Gate map: covers camcraft_motion::machining2d (contour_bore, descent_dive, contour_step).

use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::links::{Link, Links};
use camcraft_motion::machining2d::{ContourParams, Lead, Side, contour};

const PITCH: f64 = 0.2;
const INSET: f64 = 0.05;

struct Grid {
    lo: Point2,
    nx: usize,
    ny: usize,
    h: Vec<f64>,
}

impl Grid {
    fn new(lo: Point2, hi: Point2, top: f64) -> Self {
        let nx = ((hi.x - lo.x) / PITCH).ceil() as usize + 1;
        let ny = ((hi.y - lo.y) / PITCH).ceil() as usize + 1;
        Self { lo, nx, ny, h: vec![top; nx * ny] }
    }

    fn disc(&self, c: Point2, r: f64) -> Vec<usize> {
        let ix = |v: f64| ((v - self.lo.x) / PITCH).round().clamp(0.0, (self.nx - 1) as f64) as usize;
        let iy = |v: f64| ((v - self.lo.y) / PITCH).round().clamp(0.0, (self.ny - 1) as f64) as usize;
        let (i0, i1, j0, j1) = (ix(c.x - r), ix(c.x + r), iy(c.y - r), iy(c.y + r));
        let mut out = Vec::new();
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, y) = (self.lo.x + i as f64 * PITCH, self.lo.y + j as f64 * PITCH);
                if (x - c.x).hypot(y - c.y) <= r {
                    out.push(j * self.nx + i);
                }
            }
        }
        out
    }

    fn meet(&mut self, c: Point2, z: f64, r: f64, cut: bool) -> f64 {
        let deep = self.disc(c, r - INSET).iter().map(|&k| self.h[k] - z).fold(0.0_f64, f64::max);
        if cut {
            for k in self.disc(c, r) {
                self.h[k] = self.h[k].min(z);
            }
        }
        deep
    }
}

fn deepest_rapid(tp: &Toolpath, tool_r: f64, lo: Point2, hi: Point2, stock_top: f64) -> (usize, f64, usize) {
    let mut g = Grid::new(lo, hi, stock_top);
    let mut worst = (usize::MAX, 0.0_f64);
    let mut count = 0usize;
    for (i, m) in tp.moves.iter().enumerate() {
        let is_rapid = m.kind == MoveKind::Rapid;
        let mut move_hit = false;
        for (a, b) in m.segments3(0.01) {
            let len = (b.x - a.x).hypot(b.y - a.y);
            let steps = (len / PITCH).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let c = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                let d = g.meet(c, a.z + (b.z - a.z) * t, tool_r, !is_rapid);
                if is_rapid && d > 0.05 {
                    move_hit = true;
                    if d > worst.1 {
                        worst = (i, d);
                    }
                }
            }
        }
        if move_hit {
            count += 1;
        }
    }
    (worst.0, worst.1, count)
}

fn rect_ccw(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
    Loop::new(vec![Point2::new(x0, y0), Point2::new(x1, y0), Point2::new(x1, y1), Point2::new(x0, y1)]).unwrap()
}

fn rect_cw(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
    Loop::new(vec![Point2::new(x0, y0), Point2::new(x0, y1), Point2::new(x1, y1), Point2::new(x1, y0)]).unwrap()
}

fn common_params(tool_diameter: f64, entry: Entry3D, lead: Lead) -> ContourParams {
    let mut links = Links {
        level: Link::Retract,
        pass: Link::Retract,
        transition: Some(Entry3D::Ramp),
        ..Links::PLANAR
    };
    links.approach.center_cutting = true;
    links.approach.material_top = Some(32.0);
    links.approach.plunge_height = 0.5;
    ContourParams {
        tool_diameter,
        stock_to_leave: 0.0,
        clearance_z: 35.0,
        retract_z: 27.0,
        top_z: 25.0,
        bottom_z: 15.0,
        stepdown: 5.0,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        side: Side::Inside,
        lead,
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 0.0,
        tab_height: 0.0,
        entry,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links,
        picks: Default::default(),
        stock_footprint: None,
        stock_solid: None,
    }
}

fn assert_no_rapid_in_stock(name: &str, region: &Region, p: &ContourParams, half: f64) -> Toolpath {
    let tp = contour(region, p).unwrap_or_else(|e| panic!("{name}: {e}"));
    let mat = p.links.approach.material_top.unwrap_or(p.top_z);
    let (ri, rd, count) = deepest_rapid(&tp, p.tool_diameter * 0.5, Point2::new(-half, -half), Point2::new(half, half), mat);
    let at = tp.moves.get(ri).map(|m| format!("{:?} -> {:?}", m.from, m.to)).unwrap_or_default();
    assert!(
        rd <= 0.05,
        "{name}: {count} rapid(s) hit stock, worst rapid #{ri} ({at}) = {rd:.3} mm (notes: {:?})",
        tp.notes
    );
    assert!(tp.is_chained() && tp.all_finite(), "{name}: path is not chained or finite");
    tp
}

#[test]
fn repro_case1_ring_too_short_for_ramp_standin() {
    let reg = Region::new(vec![rect_ccw(-10.0, -10.0, 10.0, 10.0)]).unwrap();
    let mut p = common_params(6.0, Entry3D::Helix, Lead::None);
    p.links.ramp_angle = 1.0;
    p.links.approach.ramp_max_len = 0.5;
    p.links.approach.overlap = 2.0;
    let tp = assert_no_rapid_in_stock("case1_ring_too_short", &reg, &p, 15.0);
    assert!(
        tp.notes.iter().any(|n| n.contains("too short to ramp at the angle")),
        "expected named stand-in note: {:?}",
        tp.notes
    );
}

#[test]
fn repro_case2_chord_blocked_by_island_standin() {
    let reg = Region::new(vec![rect_ccw(-20.0, -20.0, 20.0, 20.0), rect_cw(-6.0, -6.0, 6.0, 6.0)]).unwrap();
    let mut p = common_params(3.0, Entry3D::Helix, Lead::None);
    p.links.ramp_angle = 15.0;
    p.links.approach.overlap = 25.0;
    let tp = assert_no_rapid_in_stock("case2_chord_blocked_island", &reg, &p, 25.0);
    assert!(
        !tp.notes.iter().any(|n| n.contains("ramp's chord is blocked")),
        "on-path lower level must zig-zag around the island instead of falling back to stand-in: {:?}",
        tp.notes
    );
}

#[test]
fn repro_case3a_island_pocket_plunge_arc_lead_retract() {
    let reg = Region::new(vec![rect_ccw(-20.0, -20.0, 20.0, 20.0), rect_cw(-6.0, -6.0, 6.0, 6.0)]).unwrap();
    let p = common_params(3.0, Entry3D::Plunge, Lead::Arc { radius: 2.0 });
    assert_no_rapid_in_stock("case3a_plunge_island_arc_lead", &reg, &p, 25.0);
}

#[test]
fn repro_case3b_two_islands_arc_entry_arc_lead_retract() {
    let reg = Region::new(vec![
        rect_ccw(-30.0, -20.0, 30.0, 20.0),
        rect_cw(-18.0, -6.0, -8.0, 6.0),
        rect_cw(8.0, -6.0, 18.0, 6.0),
    ])
    .unwrap();
    let mut p = common_params(3.0, Entry3D::Arc, Lead::Arc { radius: 1.32 });
    p.top_z = 0.0;
    p.bottom_z = -7.32;
    p.stepdown = 3.66;
    p.retract_z = 0.54;
    p.clearance_z = 15.0;
    p.links.approach.material_top = Some(5.89);
    assert_no_rapid_in_stock("case3b_two_islands_arc_entry", &reg, &p, 35.0);
}

#[test]
fn probe_island_pockets_and_short_rings_have_no_rapid_in_carried_stock() {
    let short_sq = Region::new(vec![rect_ccw(-10.0, -10.0, 10.0, 10.0)]).unwrap();
    let one_island = Region::new(vec![rect_ccw(-20.0, -20.0, 20.0, 20.0), rect_cw(-6.0, -6.0, 6.0, 6.0)]).unwrap();
    let two_islands = Region::new(vec![
        rect_ccw(-30.0, -20.0, 30.0, 20.0),
        rect_cw(-18.0, -6.0, -8.0, 6.0),
        rect_cw(8.0, -6.0, 18.0, 6.0),
    ])
    .unwrap();
    let geometries = [
        ("short_ring", &short_sq, 6.0, 0.5, 2.0, 15.0),
        ("one_island", &one_island, 3.0, 0.0, 25.0, 25.0),
        ("two_islands", &two_islands, 3.0, 0.0, 0.0, 35.0),
    ];
    let entries = [Entry3D::Helix, Entry3D::Plunge, Entry3D::Arc, Entry3D::Ramp];
    let transitions = [Some(Entry3D::Ramp), None];
    let leads = [Lead::None, Lead::Arc { radius: 1.32 }, Lead::Linear { length: 2.0 }];
    let links = [Link::Retract, Link::Clearance, Link::KeepDown];
    let plunge_heights = [0.0, 0.5];

    for (gname, reg, dia, max_len, overlap, half) in geometries {
        for entry in entries {
            for transition in transitions {
                for lead in leads {
                    for link in links {
                        for ph in plunge_heights {
                            let mut p = common_params(dia, entry, lead);
                            p.links.level = link;
                            p.links.pass = link;
                            p.links.transition = transition;
                            p.links.ramp_angle = if max_len > 0.0 { 1.0 } else { 15.0 };
                            p.links.approach.ramp_max_len = max_len;
                            p.links.approach.overlap = overlap;
                            p.links.approach.plunge_height = ph;
                            let name = format!("{gname}/{entry:?}/{transition:?}/{lead:?}/{link:?}/ph={ph}");
                            if let Ok(tp) = contour(reg, &p) {
                                let (ri, rd, count) = deepest_rapid(
                                    &tp,
                                    p.tool_diameter * 0.5,
                                    Point2::new(-half, -half),
                                    Point2::new(half, half),
                                    32.0,
                                );
                                if rd > 0.05 {
                                    let at = tp.moves.get(ri).map(|m| format!("{:?} -> {:?}", m.from, m.to)).unwrap_or_default();
                                    let lo = ri.saturating_sub(3);
                                    let hi = ri.saturating_add(4).min(tp.moves.len());
                                    let ctx: Vec<_> = tp.moves[lo..hi].iter().enumerate().map(|(k, m)| (lo + k, m.kind, m.from, m.to)).collect();
                                    panic!("{name}: {count} rapid(s) hit stock, worst #{ri} ({at}) = {rd:.3} mm\nctx: {ctx:#?}\nnotes: {:?}", tp.notes);
                                }
                                assert!(tp.is_chained() && tp.all_finite(), "{name}: broken path");
                            }
                        }
                    }
                }
            }
        }
    }
}
