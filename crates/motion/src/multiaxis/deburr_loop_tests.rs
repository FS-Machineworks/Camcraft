//! Pins of the multi-axis Deburr on a closed inner loop (#5636): the
//! mouth of a window, where the upright cone at one edge segment stands
//! over the breaks of its neighbours. The pass goes round the loop in
//! one piece, turns at the mitre of the tip lines, and ends where a
//! neighbour is not cut.
use super::{params, run};
use crate::cl::{MoveKind, Toolpath};
use crate::geometry::{cube, Point3, Triangle};
use crate::multiaxis::DeburrAxisMode;

const TOP: f64 = 20.0;
/// The break width, mm: a 1 mm setback on a 90-deg edge.
const WIDTH: f64 = std::f64::consts::SQRT_2;
/// The cone's radius at its top, mm: half the tool diameter of `params`.
const TOOL_R: f64 = 3.0;

/// The window's mouth loop, counter-clockwise seen from +Z: 30 x 20
/// about the origin (the opening of #5636). `arc` facets on each R4
/// corner; `arc` 0 leaves the four corners sharp.
fn mouth(arc: usize) -> Vec<(f64, f64)> {
    let (hx, hy, r) = (15.0, 10.0, 4.0);
    if arc == 0 {
        return vec![(hx, hy), (-hx, hy), (-hx, -hy), (hx, -hy)];
    }
    let mut out = Vec::new();
    for (k, (cx, cy)) in [(hx - r, hy - r), (r - hx, hy - r), (r - hx, r - hy), (hx - r, r - hy)].into_iter().enumerate() {
        for i in 0..=arc {
            let th = (k as f64 + i as f64 / arc as f64) * std::f64::consts::FRAC_PI_2;
            out.push((cx + r * th.cos(), cy + r * th.sin()));
        }
    }
    out
}

/// A closed block, 20 mm tall, with the window right through it. Its
/// outline is the mouth scaled by 2.5, so each face is a plain strip.
fn window_block(arc: usize) -> Vec<Triangle> {
    let inner = mouth(arc);
    let n = inner.len();
    let at = |(x, y): (f64, f64), k: f64, z: f64| Point3::new(x * k, y * k, z);
    let mut f = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let (it0, it1, ot0, ot1) = (at(inner[i], 1.0, TOP), at(inner[j], 1.0, TOP), at(inner[i], 2.5, TOP), at(inner[j], 2.5, TOP));
        let (ib0, ib1, ob0, ob1) = (at(inner[i], 1.0, 0.0), at(inner[j], 1.0, 0.0), at(inner[i], 2.5, 0.0), at(inner[j], 2.5, 0.0));
        for (a, b, c) in [
            (it0, ot0, ot1), // top, +Z
            (it0, ot1, it1),
            (ib0, ob1, ob0), // bottom, -Z
            (ib0, ib1, ob1),
            (ob0, ob1, ot1), // outer wall, outward
            (ob0, ot1, ot0),
            (ib0, it1, ib1), // window wall, into the opening
            (ib0, it0, it1),
        ] {
            f.push(Triangle { a, b, c });
        }
    }
    f
}

fn mouth_params(mode: DeburrAxisMode, tilt: f64) -> super::AxisDeburrParams {
    let mut p = params(mode, tilt);
    p.base.width = WIDTH;
    p.base.top_z = TOP;
    p.base.bottom_z = 10.0;
    p.base.clearance_z = 60.0;
    p.base.min_edge_angle_deg = 30.0; // not the 15-deg creases of the faceted outline
    p
}

fn in_mouth(p: &Point3) -> bool {
    p.x.abs() < 15.0 + 1e-6 && p.y.abs() < 10.0 + 1e-6 && (p.z - TOP).abs() < 1e-6
}

fn len(a: Point3, b: Point3) -> f64 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt()
}

/// The plan distance from `(x, y)` to the segment `a`-`b`.
fn seg_dist((x, y): (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let u = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - u * dx).hypot(y - a.1 - u * dy)
}

fn round(loop_pts: &[(f64, f64)]) -> f64 {
    let n = loop_pts.len();
    (0..n).map(|i| (loop_pts[i].0 - loop_pts[(i + 1) % n].0).hypot(loop_pts[i].1 - loop_pts[(i + 1) % n].1)).sum()
}

/// The declared breaks of the mouth: one polyline for each piece.
fn mouth_breaks(path: &Toolpath) -> Vec<&[Point3]> {
    path.breaks.iter().map(|b| b.edge.as_slice()).filter(|e| e.iter().all(in_mouth)).collect()
}

fn mouth_cut(path: &Toolpath) -> f64 {
    mouth_breaks(path).iter().flat_map(|e| e.windows(2)).map(|w| len(w[0], w[1])).sum()
}

/// Tip points sampled along each level feed inside the opening: the
/// cut of the mouth (the tip rides below the top face).
fn cut_tips(path: &Toolpath) -> Vec<Point3> {
    let mut out = Vec::new();
    let mut at: Option<Point3> = None;
    for m in &path.moves {
        if let Some(from) = at.filter(|f| m.kind == MoveKind::Feed && (f.z - m.to.z).abs() < 1e-9 && m.to.z < TOP && m.to.x.abs() < 15.0 && m.to.y.abs() < 10.0) {
            assert!(m.axis.is_some_and(|a| (a[2] - 1.0).abs() < 1e-9), "the mouth is cut upright, got {:?}", m.axis);
            for i in 0..=8 {
                let u = f64::from(i) / 8.0;
                out.push(Point3::new(from.x + (m.to.x - from.x) * u, from.y + (m.to.y - from.y) * u, m.to.z));
            }
        }
        at = Some(m.to);
    }
    out
}

/// The least plan distance from a tip to the walls of the mouth.
fn wall_dist(loop_pts: &[(f64, f64)], tip: &Point3) -> f64 {
    let n = loop_pts.len();
    (0..n).map(|i| seg_dist((tip.x, tip.y), loop_pts[i], loop_pts[(i + 1) % n])).fold(f64::INFINITY, f64::min)
}

/// One closed piece round the whole mouth, and no tip nearer a wall
/// than the break allows. `spread` is the most a tip stands off the
/// nearest wall, as a factor of that distance: 1 / cos(turn / 2).
fn assert_whole_loop(path: &Toolpath, loop_pts: &[(f64, f64)], spread: f64, what: &str) {
    let breaks = mouth_breaks(path);
    assert_eq!(breaks.len(), 1, "{what}: one piece round the mouth; notes: {:?}", path.notes);
    let edge = breaks[0];
    assert!(len(edge[0], edge[edge.len() - 1]) < 1e-9, "{what}: the piece closes on its start");
    let (cut, all) = (mouth_cut(path), round(loop_pts));
    assert!((cut - all).abs() < 1e-6, "{what}: breaks {cut:.3} mm of the {all:.3} mm mouth loop; notes: {:?}", path.notes);
    assert!(path.breaks.iter().all(|b| b.is_sane() && b.volume.is_some()), "{what}: each break is framed and sane");
    let tips = cut_tips(path);
    assert!(tips.len() > 8 * loop_pts.len(), "{what}: each wall is ridden");
    // The cone is `rise` wide at the top face; it may reach the break's
    // setback into a wall and no more.
    let rise = TOP - tips[0].z;
    let setback = WIDTH / (2.0 * 45f64.to_radians().sin());
    let d = TOOL_R - rise;
    assert!((rise - d - setback).abs() < 1e-9, "{what}: the cone cuts the setback {setback}, got {}", rise - d);
    for tip in &tips {
        let w = wall_dist(loop_pts, tip);
        assert!(w >= d - 1e-9, "{what}: tip {tip:?} stands {w} from a wall, the break allows {d}");
        assert!(w <= d * spread + 1e-9, "{what}: tip {tip:?} stands {w} off the walls, more than a mitre ({})", d * spread);
    }
}

#[test]
fn a_closed_window_mouth_is_broken_all_the_way_round() {
    let loop_pts = mouth(6);
    let all = round(&loop_pts);
    for (mode, tilt) in [(DeburrAxisMode::Axis5, 30.0), (DeburrAxisMode::Axis5, 85.0), (DeburrAxisMode::Axis4, 85.0)] {
        let path = run(&window_block(6), &mouth_params(mode, tilt)).expect("the mouth breaks");
        let cut = mouth_cut(&path);
        assert!(cut >= all - 1e-6, "{mode:?} at {tilt} deg breaks {cut:.2} mm of the {all:.2} mm mouth loop; notes: {:?}", path.notes);
        assert_whole_loop(&path, &loop_pts, 1.0 / 7.5f64.to_radians().cos(), &format!("{mode:?} at {tilt} deg"));
    }
}

#[test]
fn a_sharp_inner_corner_is_turned_at_the_mitre_and_not_at_the_vertex() {
    // At a 90-deg corner a tip that goes to the vertex stands on the
    // next wall's line: the cone would cut that wall by the whole
    // distance from its axis to the wall.
    let loop_pts = mouth(0);
    let path = run(&window_block(0), &mouth_params(DeburrAxisMode::Axis5, 30.0)).expect("the mouth breaks");
    assert_whole_loop(&path, &loop_pts, std::f64::consts::SQRT_2, "sharp corners");
}

/// The plan distance from `(x, y)` to the rectangle `lo`-`hi`.
fn rect_dist(tip: &Point3, lo: (f64, f64), hi: (f64, f64)) -> f64 {
    (lo.0 - tip.x).max(tip.x - hi.0).max(0.0).hypot((lo.1 - tip.y).max(tip.y - hi.1).max(0.0))
}

/// The loop's segments that no declared break touches.
fn uncut_segments(path: &Toolpath, loop_pts: &[(f64, f64)]) -> Vec<((f64, f64), (f64, f64))> {
    let n = loop_pts.len();
    let cut: Vec<(f64, f64)> = mouth_breaks(path).iter().flat_map(|e| e.windows(2)).map(|w| (0.5 * (w[0].x + w[1].x), 0.5 * (w[0].y + w[1].y))).collect();
    (0..n).map(|i| (loop_pts[i], loop_pts[(i + 1) % n])).filter(|&(a, b)| cut.iter().all(|&m| seg_dist(m, a, b) > 1e-6)).collect()
}

/// A block that hangs over part of the mouth, 0.5 mm above the top
/// face: the cone's top would touch it.
fn with_block(lo: (f64, f64), hi: (f64, f64)) -> Vec<Triangle> {
    let mut facets = window_block(6);
    facets.extend(cube(Point3::new(lo.0, lo.1, TOP + 0.5), Point3::new(hi.0, hi.1, TOP + 4.0)).facets.iter().copied());
    facets
}

/// The pass leaves the blocked part out, says so, and the cone touches
/// neither the block nor a wall whose break is not declared.
fn assert_stops_at(lo: (f64, f64), hi: (f64, f64), most: f64) -> Toolpath {
    let loop_pts = mouth(6);
    let path = run(&with_block(lo, hi), &mouth_params(DeburrAxisMode::Axis5, 30.0)).expect("the clear part of the mouth breaks");
    assert!(path.notes.iter().any(|n| n.contains("were skipped") && n.contains("unsafe entry/exit sweep")), "the skip is named: {:?}", path.notes);
    let (cut, all) = (mouth_cut(&path), round(&loop_pts));
    assert!(cut > 0.5 * all && cut < most, "breaks {cut:.2} mm of {all:.2} mm; notes: {:?}", path.notes);
    assert_eq!(mouth_breaks(&path).len(), 1, "the clear part is one piece, through the seam of the loop");
    let tips = cut_tips(&path);
    let rise = TOP - tips[0].z;
    let uncut = uncut_segments(&path, &loop_pts);
    assert!(!uncut.is_empty());
    for tip in &tips {
        // The cone is 0.5 mm narrower than `rise` at the block's foot.
        assert!(rect_dist(tip, lo, hi) >= rise + 0.5 - 1e-9, "the cone at {tip:?} touches the block");
        assert!(wall_dist(&loop_pts, tip) >= TOOL_R - rise - 1e-9, "tip {tip:?} is too near a wall");
        for &(a, b) in &uncut {
            let w = seg_dist((tip.x, tip.y), a, b);
            assert!(w >= rise - 1e-9, "the cone at {tip:?} cuts {} mm into a wall with no declared break", rise - w);
        }
    }
    path
}

#[test]
fn a_block_over_one_corner_ends_the_piece_and_the_rest_is_one_piece() {
    let all = round(&mouth(6));
    assert_stops_at((9.0, 4.0), (20.0, 15.0), all - 6.0);
}

#[test]
fn a_segment_beside_a_blocked_one_is_not_cut_into() {
    // The block stops the upper half of one corner arc. The arc facet
    // next to it is clear by itself, but its cone stands over the
    // blocked facet's break: it is left out too, and so is the stretch
    // before it, whose cone would stand over that facet.
    let all = round(&mouth(6));
    let path = assert_stops_at((13.0, 9.5), (20.0, 15.0), all - 6.0);
    let first_facet = (mouth(6)[0], mouth(6)[1]);
    assert!(uncut_segments(&path, &mouth(6)).contains(&first_facet), "the clear facet beside the blocked one is left out");
}
