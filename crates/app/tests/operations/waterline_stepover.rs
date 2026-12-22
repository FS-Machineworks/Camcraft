//! #8136: Waterline in 3D Pocket, Rotary Offset and Multi-Axis Rough
//! refuses a stepover over half the tool diameter, and nothing posts.
//! Zigzag keeps the limit of one diameter. On an indexable mill below
//! 89 degrees the limit reads the cutting diameter at the tip less two
//! nose radii, not the swept diameter (#8140 blocker law).
//!
//! Provenance: the issue's own repro; no vendor material.
//!
//! Gate map (#8136): covers app::operation::generate (the 3D Pocket, Rotary
//! Offset and Multi-Axis Rough arms), app::operation::indexable_gate (the
//! Waterline tip-width guard), motion::machining3d::params, app::posting.

use camcraft_app::commands::{AddTool, CreateOperation, EditOperationParams, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::geometry::{Mesh, Point3, Triangle, cube};
use camcraft_app::machining2d::PocketStrategy;
use camcraft_app::operation::{Height, OpParams, OpType, SrcRef, seed_params};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::{Tool, catalog};
use camcraft_app::{model, posting};
use flecs_ecs::prelude::World;

fn rough(kind: OpType, how: PocketStrategy, step: f64) -> OpParams {
    let mut p = seed_params(kind.ordinal());
    if let OpParams::Pocket3D { strategy, stepover, clearance_z, top_z, bottom_z, .. }
    | OpParams::RotaryOffset { strategy, stepover, clearance_z, top_z, bottom_z, .. }
    | OpParams::MultiAxisRough { strategy, stepover, clearance_z, top_z, bottom_z, .. } = &mut p
    {
        (*strategy, *stepover) = (how, step);
        (*clearance_z, *top_z, *bottom_z) = (Height::fixed(30.0), Height::fixed(14.0), Height::fixed(10.0));
    }
    p
}

fn part() -> SrcRef {
    SrcRef::Entity("part".into())
}

/// A round bar along X, 20 mm across, on Z 0: Rotary Offset needs a shape
/// of revolution.
fn bar() -> Mesh {
    let n = 48;
    let at = |x: f64, i: usize| {
        let (s, c) = (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
        Point3::new(x, 10.0 * c, 10.0 + 10.0 * s)
    };
    let (l, r) = (-20.0, 20.0);
    let mut f = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        f.push(Triangle::new(at(l, i), at(l, j), at(r, j)));
        f.push(Triangle::new(at(l, i), at(r, j), at(r, i)));
        f.push(Triangle::new(Point3::new(r, 0.0, 10.0), at(r, i), at(r, j)));
        f.push(Triangle::new(Point3::new(l, 0.0, 10.0), at(l, j), at(l, i)));
    }
    Mesh::from_facets(f)
}

fn job(tool: &str, stock_dz: f64, source: SrcRef, params: OpParams) -> (World, History) {
    let t = catalog().into_iter().find(|(n, _)| *n == tool).map(|(_, t)| t).expect("catalog");
    job_with(tool, t, stock_dz, source, params)
}

fn job_with(name: &str, t: Tool, stock_dz: f64, source: SrcRef, params: OpParams) -> (World, History) {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    let part = match params {
        OpParams::RotaryOffset { .. } => bar(),
        _ => cube(Point3::new(-20.0, -15.0, 0.0), Point3::new(20.0, 15.0, 10.0)),
    };
    h.execute(&world, ImportModel::from_mesh("part", part));
    let stock = StockShape::Box { dx: 40.0, dy: 30.0, dz: stock_dz };
    h.execute(&world, SetStock::new(&world, stock, Location::default()).expect("stock"));
    h.execute(&world, AddTool::new(&world, name, t).expect("tool"));
    h.execute(&world, CreateOperation::new(&world, "O", name, source, params).expect("created; generate judges it"));
    (world, h)
}

fn refusal(world: &World) -> String {
    GenerateOperation::new(world, "O").err().map(|e| e.to_string()).expect("the operation is refused")
}

/// Nothing posts and no file is written.
fn holds_the_post(world: &World, tag: &str) {
    let out = std::env::temp_dir().join(format!("camcraft-8136-{tag}-{}.nc", std::process::id()));
    let _ = std::fs::remove_file(&out);
    assert!(posting::post_setup(world, &out).is_err(), "{tag}: nothing posts");
    assert!(!out.exists(), "{tag}: no file is written");
}

fn regenerates(world: &World, h: &mut History, params: OpParams) {
    h.execute(world, EditOperationParams::new(world, "O", params).expect("edit"));
    h.execute(world, GenerateOperation::new(world, "O").expect("the named limit generates"));
    let e = model::find_by_name(world, "O").expect("op");
    assert!(model::toolpath_of(world, &e).is_some(), "a path is cached");
}

#[test]
fn a_wide_waterline_stepover_is_refused_and_does_not_post() {
    for (kind, tool) in [(OpType::Pocket3D, "EM-0600-4FL"), (OpType::RotaryOffset, "BN-0600"), (OpType::MultiAxisRough, "BN-0600")] {
        for step in [3.1, 6.0] {
            let (world, _h) = job(tool, 24.0, part(), rough(kind, PocketStrategy::Waterline, step));
            let why = refusal(&world);
            let want = format!("stepover {step:.3} mm leaves bands the tool cannot reach (at most 3.000 mm for the Waterline strategy");
            assert!(why.contains(&want), "{kind:?}: {why}");
            holds_the_post(&world, &format!("{kind:?}-{step}"));
        }
        // At the limit, and for rows up to the diameter, the stepover is
        // not what stops an operation.
        for (how, step) in [(PocketStrategy::Waterline, 3.0), (PocketStrategy::Zigzag, 6.0), (PocketStrategy::Auto, 6.0)] {
            let (world, _h) = job(tool, 24.0, part(), rough(kind, how, step));
            let why = GenerateOperation::new(&world, "O").err().map(|e| e.to_string()).unwrap_or_default();
            assert!(!why.contains("stepover"), "{kind:?} {how:?} at {step}: {why}");
        }
    }
}

#[test]
fn a_waterline_at_the_named_limit_generates() {
    let (world, mut h) = job("EM-0600-4FL", 14.0, part(), rough(OpType::Pocket3D, PocketStrategy::Waterline, 4.0));
    assert!(refusal(&world).contains("at most 3.000 mm"));
    regenerates(&world, &mut h, rough(OpType::Pocket3D, PocketStrategy::Waterline, 3.0));
}

/// The #8140 blocker law: on an indexable mill below 89 degrees the
/// Waterline limit reads the cutting diameter at the tip less two nose
/// radii, not the swept diameter. The 45-degree face mill (DC 50,
/// Tool.diameter 60, insert r 0.8) is limited to (50 - 1.6) / 2 = 24.2 mm,
/// where half the swept diameter would still say 30 mm and leave posts of
/// the full depth between the rings.
#[test]
fn a_waterline_stepover_over_the_tip_width_is_refused_on_a_face_mill() {
    // The facts mirror the derived starter body of the indexable catalog
    // (FaceMill45, four seats). The catalog pane itself lists no face
    // mill, so the tool is built over a catalog base, the pattern of the
    // rotary-flow tests.
    let facts = camcraft_tools::milling_cutter::IndexableFacts {
        nominal_diameter: 50.0,
        max_diameter: 60.0,
        diameter_basis: camcraft_tools::milling_cutter::DiameterBasis::Max,
        lead_angle_deg: Some(45.0),
        apmx: 3.0,
        max_ramp_angle_deg: None,
        insert_grade: None,
        body_material: None,
        occupied_seats: 4,
        engaged_edges_per_insert: 1,
    };
    let base = catalog().into_iter().find(|(n, _)| *n == "EM-0600-4FL").map(|(_, t)| t).expect("catalog");
    let mill = Tool { indexable: Some(facts), diameter: 60.0, corner_r: 0.8, ..base };
    let (world, _h) = job_with("FM-0500-SEHT", mill.clone(), 24.0, part(), rough(OpType::Pocket3D, PocketStrategy::Waterline, 28.0));
    let why = refusal(&world);
    assert!(why.contains("at most 24.200 mm"), "the tip-width limit is named: {why}");
    assert!(!why.contains("half the tool diameter"), "the swept-diameter law is not the one: {why}");
    holds_the_post(&world, "face-mill-tip-width");
    // Under the tip-width limit the stepover is not what stops the op.
    let (world, _h) = job_with("FM-0500-SEHT", mill.clone(), 24.0, part(), rough(OpType::Pocket3D, PocketStrategy::Waterline, 24.0));
    let why = GenerateOperation::new(&world, "O").err().map(|e| e.to_string()).unwrap_or_default();
    assert!(!why.contains("stepover"), "24 mm is under the tip-width limit: {why}");
}
