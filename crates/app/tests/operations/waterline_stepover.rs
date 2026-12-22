//! #8136: Waterline in 3D Pocket, Rotary Offset and Multi-Axis Rough
//! refuses a stepover over half the tool diameter, and nothing posts.
//! Zigzag keeps the limit of one diameter.
//!
//! Provenance: the issue's own repro; no vendor material.
//!
//! Gate map (#8136): covers app::operation::generate (the 3D Pocket, Rotary
//! Offset and Multi-Axis Rough arms), motion::machining3d::params,
//! app::posting.

use camcraft_app::commands::{AddTool, CreateOperation, EditOperationParams, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::geometry::{Mesh, Point3, Triangle, cube};
use camcraft_app::machining2d::PocketStrategy;
use camcraft_app::operation::{Height, OpParams, OpType, SrcRef, seed_params};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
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
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    let part = match params {
        OpParams::RotaryOffset { .. } => bar(),
        _ => cube(Point3::new(-20.0, -15.0, 0.0), Point3::new(20.0, 15.0, 10.0)),
    };
    h.execute(&world, ImportModel::from_mesh("part", part));
    let stock = StockShape::Box { dx: 40.0, dy: 30.0, dz: stock_dz };
    h.execute(&world, SetStock::new(&world, stock, Location::default()).expect("stock"));
    let t = catalog().into_iter().find(|(n, _)| *n == tool).map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, tool, t).expect("tool"));
    h.execute(&world, CreateOperation::new(&world, "O", tool, source, params).expect("created; generate judges it"));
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
