//! Issue #8352: a turning insert with no holder body, judged against the
//! workholding by its cutting footprint, not by its path point. The path
//! of a turning insert is the nose centre; the nose stands a nose radius
//! below it, so jaws that end in that band are struck. Steel that turns
//! with the part is revolved about the spindle, so a block at any angle
//! is seen; the same block declared fixed is struck only where the tool
//! meets it.
//!
//! Gate map (M4.4): covers camcraft_app::operation::turning_pick_steel
//! (`footprint_hits`) and camcraft_app::fixture_struck (`op_hits`).
//! Lane shape (M4.4): all tests here run in seconds.
//!
//! Provenance: our own fixtures (the issue's stepped part, bar and
//! chuck); no vendor material consulted.

mod common;

use flecs_ecs::prelude::World;

use camcraft_app::accessory::chuck::Grip;
use camcraft_app::accessory::{Accessory, JawChuck};
use camcraft_app::commands::{
    AccessoryPlacement, CreateOperation, GenerateOperation, History, ImportModel, InsertAccessory, LoadMachine, SelectPost, SetFixtureFixed,
    SetStock, TagFixture,
};
use camcraft_app::fixture;
use camcraft_app::geometry::{IDENTITY_Q, Mesh, Point3, Triangle};
use camcraft_app::model;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::posting;
use camcraft_app::schema::{Location, PostRef};
use camcraft_app::stock::StockShape;
use camcraft_app::verify::Warning;
use camcraft_app::world::new_world;

use common::bore::*;

const INSERT: &str = "TN-1600-0R8";

/// The issue's lathe document: diameter 40 from z -40 to -20, diameter
/// 30 from z -20 to 0, in a 44 mm bar from z -42 to 2, the catalog insert
/// (nose radius 0.8, no holder body) on the rack.
fn doc() -> (World, History) {
    let world = new_world();
    let mut history = History::default();
    history.execute(&world, LoadMachine::new(&world, "lathe.mch".into(), Some(machine("lathe"))).expect("lathe"));
    history.execute(&world, SelectPost::new(&world, PostRef::Named("Fanuc Lathe".into())).expect("lathe post"));
    add_tool(&world, &mut history, INSERT);
    let part = revolve(&[(0.0, -40.0), (20.0, -40.0), (20.0, -20.0), (15.0, -20.0), (15.0, 0.0), (0.0, 0.0)]);
    history.execute(&world, ImportModel::from_mesh("step", part));
    let shape = StockShape::Cylinder { diameter: 44.0, height: 44.0 };
    let at = Location { pos: Point3::new(0.0, 0.0, -42.0), ..Location::default() };
    history.execute(&world, SetStock::new(&world, shape, at).expect("bar"));
    (world, history)
}

/// Profile Rough on the part, stepdown 0.5, stock to leave 0.25: its
/// first rapid runs down to the nose centre at z -40, so the nose's
/// lowest point is at z -40.8.
fn rough(world: &World, history: &mut History) {
    let params = OpParams::ProfileRough {
        tolerance: 0.05,
        clearance_z: Height::fixed(30.0),
        top_z: Height::fixed(2.0),
        bottom_z: Height::fixed(-40.0),
        stepdown: 0.5,
        stock_to_leave: 0.25,
        feed: 150.0,
        plunge_feed: 80.0,
        picks: Default::default(),
    };
    let op = CreateOperation::new(world, "R1", INSERT, SrcRef::Entity("step".into()), params).expect("create");
    history.execute(world, op);
    history.execute(world, GenerateOperation::new(world, "R1").expect("generate"));
}

fn fixture_hits(world: &World) -> Vec<usize> {
    let c = cache(world, "R1").expect("cached");
    c.warnings.iter().filter_map(|w| match *w {
        Warning::FixtureHit { at, .. } => Some(at),
        _ => None,
    }).collect()
}

fn post(world: &World, tag: &str) -> Result<(), String> {
    let out = std::env::temp_dir().join(format!("camcraft-nose-8352-{tag}-{}.nc", std::process::id()));
    let r = posting::post_setup(world, &out).map(|_| ());
    let _ = std::fs::remove_file(&out);
    r
}

/// A 3-jaw chuck gripping the 44 mm bar, its jaws reaching out to r 34
/// and ending at `end`.
fn jaws_ending_at(end: f64) -> (Vec<usize>, Result<(), String>) {
    let (world, mut history) = doc();
    insert_jaws(&world, &mut history, end);
    rough(&world, &mut history);
    (fixture_hits(&world), post(&world, &format!("jaws{}", (end * -10.0).round())))
}

fn insert_jaws(world: &World, history: &mut History, end: f64) {
    let chuck = Accessory::ThreeJawChuck(JawChuck {
        body_diameter: 120.0,
        body_length: 30.0,
        bore_diameter: 20.0,
        grip_diameter: 44.0,
        jaw_length: 12.0,
        jaw_width: 10.0,
        jaw_height: 6.0,
        grip: Grip::Outside,
        step_height: 0.0,
        step_depth: 0.0,
    });
    let at = Location { pos: Point3::new(0.0, 0.0, end - 6.0), rot: IDENTITY_Q };
    history.execute(world, InsertAccessory::new(world, &chuck, None, AccessoryPlacement::At(at)).expect("a sane chuck"));
    let e = model::find_by_name(world, "3-jaw chuck").expect("placed");
    let b = model::entity_world_aabb(world, &e).expect("box");
    assert!((b.max.z - end).abs() < 1e-9, "the jaws end at {end}: {b:?}");
}

#[test]
fn jaws_that_end_inside_the_nose_band_block_the_post() {
    // The nose's lowest point is at z -40.8; the centre at z -40.
    for end in [-39.9, -40.1, -40.3, -40.5, -40.7] {
        let (hits, posted) = jaws_ending_at(end);
        assert!(!hits.is_empty(), "jaws ending at z {end} went unnamed");
        let Err(e) = posted else { panic!("the nose ran into jaws ending at z {end} and posted") };
        assert!(e.contains("post blocked") && e.contains("strikes a fixture"), "{e}");
    }
}

#[test]
fn jaws_placed_after_generation_are_judged_at_the_post() {
    // The post gate judges the steel as it stands now, not the
    // generation's warnings: jaws set in the nose band after the path
    // was made block the post.
    let (world, mut history) = doc();
    rough(&world, &mut history);
    assert!(fixture_hits(&world).is_empty());
    post(&world, "late-none").expect("no steel, the rough posts");
    insert_jaws(&world, &mut history, -40.5);
    let e = post(&world, "late-jaws").expect_err("the nose ran into jaws set after generation and posted");
    assert!(e.contains("post blocked") && e.contains("strikes a fixture"), "{e}");
}

#[test]
fn jaws_that_end_below_the_nose_post() {
    let (hits, posted) = jaws_ending_at(-40.9);
    assert!(hits.is_empty(), "{hits:?}");
    posted.expect("jaws clear of the nose post");
}

fn cuboid(lo: [f64; 3], hi: [f64; 3]) -> Vec<Triangle> {
    let c = |i: usize| Point3::new(if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] });
    let quads = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    quads.iter().flat_map(|q| [Triangle::new(c(q[0]), c(q[1]), c(q[2])), Triangle::new(c(q[0]), c(q[2]), c(q[3]))]).collect()
}

/// A 1-2-3 block 25.5 mm from the spindle axis, from z -25 to 0.4, on
/// one side (`(dx, dy)` its outward direction), turning with the part
/// unless `fixed`. The tool works on the +y side.
fn block_on(side: (f64, f64), fixed: bool) -> (Vec<usize>, Result<(), String>) {
    let (world, mut history) = doc();
    let (near, far, half) = (25.5, 25.5 + 25.4, 25.4);
    let (lo, hi) = match side {
        (1.0, _) => ([near, -half, -25.0], [far, half, 0.4]),
        (-1.0, _) => ([-far, -half, -25.0], [-near, half, 0.4]),
        (_, 1.0) => ([-half, near, -25.0], [half, far, 0.4]),
        _ => ([-half, -far, -25.0], [half, -near, 0.4]),
    };
    history.execute(&world, ImportModel::from_mesh("block", Mesh::from_facets(cuboid(lo, hi))));
    history.execute(&world, TagFixture::new(&world, "block", None).expect("mark the block"));
    if fixed {
        history.execute(&world, SetFixtureFixed::new(&world, "block", true).expect("fix the block"));
    }
    let e = model::find_by_name(&world, "block").expect("placed");
    assert_eq!(fixture::def_of(&world, &e).expect("a fixture").fixed, fixed);
    rough(&world, &mut history);
    let tag = format!("block{}{}{}", side.0, side.1, fixed);
    (fixture_hits(&world), post(&world, &tag))
}

const SIDES: [(f64, f64); 4] = [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)];

#[test]
fn a_block_turning_with_the_part_is_struck_on_every_side() {
    // The rapids run at nose radius 25.8 to 27.4 over the block's length,
    // so the revolved block meets them wherever it stands.
    for side in SIDES {
        let (hits, posted) = block_on(side, false);
        assert!(!hits.is_empty(), "the turning block on side {side:?} went unnamed");
        let Err(e) = posted else { panic!("the turning block on side {side:?} posted") };
        assert!(e.contains("post blocked") && e.contains("strikes a fixture"), "{e}");
    }
}

#[test]
fn a_fixed_block_is_struck_only_where_the_tool_meets_it() {
    for side in SIDES {
        let (hits, posted) = block_on(side, true);
        if side == (0.0, 1.0) {
            assert!(!hits.is_empty(), "the fixed block on the tool's side went unnamed");
            posted.expect_err("the fixed block on the tool's side posted");
        } else {
            assert!(hits.is_empty(), "the fixed block on side {side:?}: {hits:?}");
            posted.unwrap_or_else(|e| panic!("the fixed block on side {side:?} is clear of the tool: {e}"));
        }
    }
}
