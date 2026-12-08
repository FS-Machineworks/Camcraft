//! #3325 (the 2D Offset slice of #1448): the start and exit picks on the
//! Offset's rings. A 40 x 30 pocket, a tool of radius 4 and a step of 4:
//! the cutter-centre area is x 4..36, y 4..26, the core ring (cut first
//! under Pass starts at Auto) is x 12..28, y 12..18 and the wall ring is
//! cut last. A pick that the rings or the entry cannot hold is refused by
//! name.
//!
//! Gate map: covers camcraft_motion::machining2d (offset_picks, pocket,
//! pocket_emit, pocket_avoid, pass_start) and
//! camcraft_motion::machining3d (level_seam).
//! Provenance: first principles - hand-computed rectangle offsets; no
//! vendor material consulted.

use crate::common::shape_mask::{CutDepth, MaskSpec, ShapeMask};
use camcraft_motion::cl::{MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::links::Links;
use camcraft_motion::machining2d::{
    CornerRelief, GenError, OFFSET_PICK_Z_UNREAD, PassStart, PocketParams, PocketStrategy, StartSide, offset_picked_on,
    pocket_started_on,
};
use camcraft_motion::machining3d::LevelSeam;

fn pocket() -> Region {
    let pts = vec![Point2::new(0.0, 0.0), Point2::new(40.0, 0.0), Point2::new(40.0, 30.0), Point2::new(0.0, 30.0)];
    Region::new(vec![Loop::new(pts).expect("loop")]).expect("region")
}

fn params(entry: Entry3D) -> PocketParams {
    PocketParams {
        tool_diameter: 8.0,
        stepover: 4.0,
        stock_to_leave: 0.0,
        clearance_z: 10.0,
        retract_z: Some(2.0),
        top_z: 0.0,
        bottom_z: -4.0,
        stepdown: 2.0,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: true,
        strategy: PocketStrategy::Waterline,
        entry,
        helix_radius: 1.5,
        optimal_load: 0.25,
        blend_turns: false,
        blend_radius: None,
        links: Links::PLANAR,
    }
}

type Pick = Option<(f64, f64)>;

fn seam(start: Pick, exit: Pick) -> LevelSeam {
    let p = |(x, y)| Point2::new(x, y);
    LevelSeam { start: start.map(p), exit: exit.map(p), z_unread: false }
}

fn cut(entry: Entry3D, side: PassStart, s: &LevelSeam) -> Result<Toolpath, GenError> {
    offset_picked_on(&pocket(), &params(entry), None, &CornerRelief::default(), &StartSide::from(side), s)
}

fn near(p: camcraft_motion::geometry::Point3, x: f64, y: f64) -> bool {
    (p.x - x).abs() < 2e-3 && (p.y - y).abs() < 2e-3
}

/// Where each level's plunge lands.
fn plunges(t: &Toolpath, z: f64) -> Option<camcraft_motion::geometry::Point3> {
    t.moves.iter().find(|m| m.kind == MoveKind::Plunge && (m.to.z - z).abs() < 1e-6).map(|m| m.to)
}

/// The end of the last flat cut.
fn last_cut(t: &Toolpath) -> camcraft_motion::geometry::Point3 {
    t.moves
        .iter()
        .rev()
        .find(|m| m.feed.is_some() && (m.from.z - m.to.z).abs() < 1e-6)
        .map(|m| m.to)
        .expect("a cut")
}

/// The swept disc stays in the pocket and leaves no more at the floor
/// than the automatic path does (the four inside corners).
fn clean(name: &str, side: PassStart, entry: Entry3D, t: &Toolpath) {
    let region = pocket();
    let left = |path: &Toolpath| {
        let mask = ShapeMask::evaluate(&MaskSpec {
            name,
            expected: &region,
            path,
            tool_diameter: 8.0,
            cell: 0.1,
            depth: CutDepth::NearZ { z: -4.0, tol: 1e-3 },
            diff_dir: None,
        })
        .expect("mask");
        mask.assert_no_overcut();
        mask.metrics().uncut_area
    };
    let auto = cut(entry, side, &LevelSeam::default()).expect("automatic");
    let (picked, auto) = (left(t), left(&auto));
    assert!(picked <= auto + 0.05, "{name}: the picks leave {picked:.3} mm2, the automatic path {auto:.3}");
}

#[test]
fn each_level_descends_at_the_start_and_the_cut_ends_at_the_exit() {
    let t = cut(Entry3D::Plunge, PassStart::Auto, &seam(Some((20.0, 11.0)), Some((37.0, 15.0)))).expect("picked");
    for z in [-2.0, -4.0] {
        let d = plunges(&t, z);
        assert!(d.is_some_and(|d| near(d, 20.0, 12.0)), "Z {z}: the level descends at the start: {d:?}");
    }
    assert!(near(last_cut(&t), 36.0, 15.0), "the cut ends at the exit: {:?}", last_cut(&t));
    clean("offset_picks_auto", PassStart::Auto, Entry3D::Plunge, &t);
}

#[test]
fn a_helix_entry_goes_down_beside_the_start() {
    let t = cut(Entry3D::Helix, PassStart::Auto, &seam(Some((20.0, 12.0)), None)).expect("picked");
    clean("offset_picks_helix", PassStart::Auto, Entry3D::Helix, &t);
}

#[test]
fn outside_takes_a_start_on_the_wall_ring() {
    let t = cut(Entry3D::Plunge, PassStart::Outside, &seam(Some((4.0, 20.0)), None)).expect("picked");
    // The entry rule dives beside the wall and links onto the ring at the
    // pick.
    for z in [-2.0, -4.0] {
        let k = t.moves.iter().position(|m| m.kind == MoveKind::Plunge && (m.to.z - z).abs() < 1e-6).expect("a plunge");
        let on = t.moves[k + 1].to;
        assert!(near(on, 4.0, 20.0), "Z {z}: the wall ring is joined at the pick: {on:?}");
    }
    clean("offset_picks_outside", PassStart::Outside, Entry3D::Plunge, &t);
}

#[test]
fn no_pick_is_the_automatic_path() {
    for side in [PassStart::Auto, PassStart::Inside, PassStart::Outside] {
        let auto = pocket_started_on(&pocket(), &params(Entry3D::Helix), &[], &CornerRelief::default(), &StartSide::from(side))
            .expect("automatic");
        assert_eq!(cut(Entry3D::Helix, side, &LevelSeam::default()).expect("no pick"), auto, "{side:?}");
    }
}

#[test]
fn an_impossible_pick_is_refused_by_name() {
    let refusal = |s: Pick, e: Pick| cut(Entry3D::Plunge, PassStart::Auto, &seam(s, e)).err().map(|e| e.to_string()).unwrap_or_default();
    // (0, 0) is 17 mm from the core ring: farther than 1.5 diameters.
    let why = refusal(Some((0.0, 0.0)), None);
    assert!(why.contains("start point (0.000, 0.000)") && why.contains("first ring of the 2D Offset"), "{why}");
    let why = refusal(None, Some((80.0, 15.0)));
    assert!(why.contains("exit point (80.000, 15.000)") && why.contains("last ring"), "{why}");
}

#[test]
fn a_stated_z_is_named_as_not_read() {
    let mut s = seam(Some((20.0, 12.0)), None);
    s.z_unread = true;
    let t = cut(Entry3D::Plunge, PassStart::Auto, &s).expect("picked");
    assert!(t.notes.iter().any(|n| n == OFFSET_PICK_Z_UNREAD), "{:?}", t.notes);
}
