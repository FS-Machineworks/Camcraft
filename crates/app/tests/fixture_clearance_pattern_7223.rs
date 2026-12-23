//! #7223: pinning tests for pattern-folder shifted copies in the fixture
//! clearance report (`ClearanceStatus::Collision`, `ClearanceStatus::Warning`,
//! and `ClearanceStatus::Pass` when the offending copy is disabled).
//!
//! Provenance: our own end-to-end pinning tests modeled on
//! `tests/mcp/pattern_folder_law.rs`.

use camcraft_app::commands::{
    AddTool, CreateOperation, CreatePatternFolder, GenerateOperation, History,
    SetPatternInstanceEnabled, SetStock, TagFixture,
};
use camcraft_app::fixture_clearance::{self, ClearanceStatus};
use camcraft_app::geometry::{Point3, Triangle};
use camcraft_app::model;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::posting::{self, PostWarningKind};
use camcraft_app::schema::{PatternKind, PatternOrder};
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog as tool_catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;

fn build_patterned_face(count: u32) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(
        &world,
        SetStock::new(&world, StockShape::Box { dx: 30.0, dy: 30.0, dz: 20.0 }, Default::default())
            .expect("box stock"),
    );
    let tool = tool_catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-1000-4FL")
        .map(|(_, t)| t)
        .expect("EM-1000-4FL in catalog");
    h.execute(&world, AddTool::new(&world, "EM-1000-4FL", tool).expect("add tool"));

    let params = OpParams::Face {
        floor_stock: 0.0,
        holes: Default::default(),
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        stepover: 12.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(19.5),
        top_z: None,
        stepdown: None,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    };
    h.execute(&world, CreateOperation::new(&world, "Face1", "EM-1000-4FL", SrcRef::Stock, params).expect("Face1"));
    h.execute(&world, GenerateOperation::new(&world, "Face1").expect("gen Face1"));

    let kind = PatternKind::Linear { dir: [1.0, 0.0, 0.0], count, spacing: 40.0 };
    h.execute(
        &world,
        CreatePatternFolder::new(&world, &kind, PatternOrder::ByTool, &["Face1".to_owned()])
            .expect("Pattern1"),
    );
    (world, h)
}

fn spawn_block_fixture(world: &World, h: &mut History, lo: Point3, hi: Point3) {
    let block = model::spawn(world, "Block");
    let tri = Triangle::new(lo, hi, Point3::new(lo.x, hi.y, hi.z));
    model::set_facets(world, &block, vec![tri].into());
    model::set_rev(world, &block, 1);
    h.execute(world, TagFixture::new(world, "Block", None).expect("tag Block"));
}

#[test]
fn pattern_copy_striking_fixture_reports_collision_until_disabled() {
    let (world, mut h) = build_patterned_face(3);
    let stock = model::stock_world_aabb(&world).expect("stock box");
    spawn_block_fixture(
        &world,
        &mut h,
        Point3::new(stock.min.x + 50.0, stock.min.y, 0.0),
        Point3::new(stock.min.x + 60.0, stock.max.y, 22.0),
    );

    let gate = posting::verification_gate(&world);
    assert!(
        gate.iter().any(|p| p.contains("Face1 copy 2 (Pattern1)") && p.contains("Block")),
        "post gate must block copy 2: {gate:?}"
    );

    let rep = fixture_clearance::for_setup(&world, None);
    assert_eq!(rep.status, ClearanceStatus::Collision, "copy 2 strike must report Collision");
    let copy1 = rep.operations.iter().find(|o| o.name == "Face1").expect("Face1");
    let copy1_block = copy1.entries.iter().find(|e| e.fixture == "Block").expect("copy 1 Block");
    assert!(!copy1_block.collision && copy1_block.clearance.min_distance_mm > 0.0);

    let copy2 = rep
        .operations
        .iter()
        .find(|o| o.name == "Face1 copy 2 (Pattern1)")
        .expect("Face1 copy 2 (Pattern1) report row");
    assert!(copy2.checked);
    let copy2_block = copy2.entries.iter().find(|e| e.fixture == "Block").expect("copy 2 Block");
    assert!(copy2_block.collision);
    assert!(
        copy2_block.clearance.min_distance_mm < 0.0,
        "expected negative clearance on copy 2, got {}",
        copy2_block.clearance.min_distance_mm
    );

    // Disabling copy 2 clears both the post gate and the clearance report.
    h.execute(&world, SetPatternInstanceEnabled::new(&world, "Pattern1", 2, false).expect("copy 2 off"));
    assert!(posting::verification_gate(&world).is_empty(), "copy 2 disabled: gate must pass");
    let rep_off = fixture_clearance::for_setup(&world, None);
    assert_eq!(rep_off.status, ClearanceStatus::Pass, "copy 2 disabled: clearance must pass: {rep_off:?}");
    assert!(
        !rep_off.operations.iter().any(|o| o.name == "Face1 copy 2 (Pattern1)"),
        "disabled copy 2 must not be judged"
    );
}

#[test]
fn pattern_copy_below_threshold_emits_warning_naming_copy() {
    let (world, mut h) = build_patterned_face(2);
    let stock = model::stock_world_aabb(&world).expect("stock box");
    // Face1 cuts at Z = 19.5; placing Block top at Z = 19.2 gives 0.300 mm clearance under copy 2.
    spawn_block_fixture(
        &world,
        &mut h,
        Point3::new(stock.min.x + 50.0, stock.min.y, 0.0),
        Point3::new(stock.min.x + 60.0, stock.max.y, 19.2),
    );

    let rep = fixture_clearance::for_setup(&world, None);
    assert_eq!(rep.status, ClearanceStatus::Warning, "{rep:?}");
    assert_eq!(rep.warnings.len(), 1, "{:?}", rep.warnings);
    let w = &rep.warnings[0];
    assert_eq!(w.op_name, "Face1 copy 2 (Pattern1)");
    assert_eq!(w.fixture, "Block");
    assert!((w.distance_mm - 0.300).abs() < 0.01, "got {:.4} mm", w.distance_mm);
    assert!(w.message.contains("Face1 copy 2 (Pattern1)"), "{}", w.message);

    let posted = posting::post_setup_unwritten(&world).expect("positive clearance posts with warning");
    assert!(posted.warning_kinds.contains(&PostWarningKind::FixtureClearance));
    assert!(
        posted.warnings.iter().any(|msg| msg.contains("Face1 copy 2 (Pattern1)") && msg.contains("0.300 mm")),
        "{:?}",
        posted.warnings
    );
}
