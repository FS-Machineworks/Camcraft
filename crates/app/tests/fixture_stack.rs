//! #8329: a fixture that stands over another fixture with a gap stands on it
//! on the machine, so the lower one is higher than the model shows. A cut
//! past the part towards it must not pass the gate on the modelled height.
//! Provenance: the job of the issue (60 x 48 x 12 part on a 30 x 30 x 3
//! block on a 12 x 12 in plate); no vendor material consulted.
//!
//! Gate map (#8329): covers app::fixture_stack, app::posting (verification).

use flecs_ecs::prelude::World;

use camcraft_app::accessory::Accessory;
use camcraft_app::commands::{
    AccessoryPlacement, AddTool, CreateOperation, GenerateOperation, History, ImportModel, InsertAccessory, InsertPlate,
    PlatePlacement, SetStock,
};
use camcraft_app::geometry::{IDENTITY_Q, Point3, cube};
use camcraft_app::machining2d::{Lead, Side};
use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::plate;
use camcraft_app::posting;
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;

const TOOL: &str = "EM-1000-4FL";

fn at(x: f64, y: f64, z: f64) -> Location {
    Location { pos: Point3::new(x, y, z), rot: IDENTITY_Q }
}

fn contour(bottom: f64) -> OpParams {
    OpParams::Contour {
        floor_stock: 0.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(30.0),
        retract_z: Height::fixed(20.0),
        top_z: Height::fixed(12.0),
        bottom_z: Height::fixed(bottom),
        stepdown: 4.0,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: true,
        side: Side::Auto,
        lead: Lead::None,
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 5.0,
        tab_height: 1.0,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        links: camcraft_app::links::Links::PLANAR,
        chain_overrides: Vec::new(),
        finish: None,
        finish_feed: None,
        picks: Default::default(),
    }
}

/// The part in its own stock (Z 0..12) and a contour round it to `bottom`.
fn part(bottom: f64) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(0.0, 0.0, 0.0), Point3::new(60.0, 48.0, 12.0))));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 48.0, dz: 12.0 }, Location::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("tool");
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
    h.execute(&world, CreateOperation::new(&world, "Op", TOOL, SrcRef::Entity("part".into()), contour(bottom)).expect("op"));
    h.execute(&world, GenerateOperation::new(&world, "Op").expect("generates"));
    (world, h)
}

/// The block under the part (Z -3..0).
fn block(world: &World, h: &mut History) {
    let b = Accessory::Block { length: 30.0, width: 30.0, height: 3.0 };
    h.execute(world, InsertAccessory::new(world, &b, None, AccessoryPlacement::At(at(30.0, 24.0, -3.0))).expect("block"));
}

/// The plate under the block, its top at `top`.
fn plate_at(world: &World, h: &mut History, top: f64) {
    let p = plate::preset("12 x 12 in").expect("preset").params();
    h.execute(world, InsertPlate::new(world, &p, None, PlatePlacement::At(at(-122.4, -128.4, top))).expect("plate"));
}

#[test]
fn a_cut_into_the_plate_that_the_block_stands_on_is_struck() {
    let (world, mut h) = part(-4.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -3.0);
    let problems = posting::verification_gate(&world);
    assert!(problems.iter().any(|p| p.contains("strikes a fixture")), "{problems:?}");
}

#[test]
fn a_plate_modelled_under_a_gap_holds_the_post_by_name_with_the_distance() {
    let (world, mut h) = part(-4.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -5.0);
    let problems = posting::verification_gate(&world);
    assert!(
        problems.iter().any(|p| p.contains("Block") && p.contains("Plate 12 x 12 in") && p.contains("2.000 mm")),
        "the block hangs 2 mm over the plate and nothing holds the post: {problems:?}"
    );
}
