//! #8143: an operation reads the material in force for its setup - the
//! setup stock's, else the document's (`stock_material::in_force`) - for
//! every cutting-data read: the tool's running rpm / feed, the suggestion
//! of each tool family (drill, end mill, turning), the machine's power
//! check, and the post's one-speed-for-one-tool clause. Each test prints
//! the state it set (stock, document, in force) before it asserts.
//!
//! Gate map: covers app::cutting (suggest), app::cutting_rows
//! (running_with, row_of), app::commands (SetStockMaterial, SetWorkMaterial,
//! AddTool), app::machine (power check), app::shared_tool_rows.
//!
//! Provenance: our own tests over our own commands; the drill is the
//! catalog's DR-0680 with two stated rows.

use flecs_ecs::prelude::World;

use camcraft_app::commands::{
    AddTool, CreateOperation, CreateSetup, EditOperationLinks, GenerateOperation, History, LoadMachine, SetStock, SetStockMaterial,
    SetWorkMaterial,
};
use camcraft_app::cutting;
use camcraft_app::cutting_rows;
use camcraft_app::machine::{Coolant, Machine, check_document};
use camcraft_app::model;
use camcraft_app::operation::{Height, KindInfo, OpParams, SrcRef, seed_params};
use camcraft_app::shared_tool_rows;
use camcraft_app::stock::StockShape;
use camcraft_app::stock_material;
use camcraft_app::tool_cutting_rows::CuttingRow;
use camcraft_app::tools::{Tool, ToolMaterial, WorkMaterial, catalog};
use camcraft_app::world::new_world;

const STEEL_ROW: CuttingRow = CuttingRow::plain(Some(WorkMaterial::MildSteel), 1500.0, 120.0);
const ALU_ROW: CuttingRow = CuttingRow::plain(Some(WorkMaterial::Aluminium6061), 9000.0, 700.0);

fn catalog_tool(name: &str) -> Tool {
    catalog().into_iter().find(|(n, _)| *n == name).map(|(_, t)| t).expect("catalog entry")
}

/// DR-0680 (6600 rpm, 630 mm/min: its Unknown row) with a mild steel row and an aluminium row.
fn drill() -> Tool {
    Tool { tool_material: Some(ToolMaterial::Hss), cutting: vec![STEEL_ROW, ALU_ROW], ..catalog_tool("DR-0680") }
}

fn read(w: &World, n: &str) -> Tool {
    model::find_by_name(w, n).and_then(|e| model::tool_of(w, &e)).expect("tool")
}

fn state_line(w: &World, what: &str) -> String {
    let line = format!(
        "{what}: stock {:?}, document {:?}, in force {:?}",
        stock_material::of_setup(w, None),
        cutting::material_of(w),
        stock_material::in_force(w, None)
    );
    eprintln!("{line}");
    line
}

fn doc_with(name: &str, tool: Tool, kind: &str, op: &str) -> (World, History) {
    let w = new_world();
    let mut h = History::default();
    h.execute(&w, AddTool::new(&w, name, tool).expect("tool"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    let params = seed_params(KindInfo::ALL.iter().position(|k| k.label == kind).expect("kind"));
    h.execute(&w, CreateOperation::new(&w, op, name, SrcRef::Stock, params).expect("op"));
    (w, h)
}

#[test]
fn a_stock_material_alone_drives_the_drill_row_the_tool_numbers_and_the_suggestion() {
    let (w, mut h) = doc_with("DR", drill(), "Drill", "Drill1");
    state_line(&w, "before");
    assert_eq!((read(&w, "DR").rpm, read(&w, "DR").feed), (6600.0, 630.0), "the Unknown row runs");
    let err = cutting::suggest(&w, "Drill1").expect_err("no material anywhere");
    assert!(err.contains("no workpiece material is stated"), "{err}");

    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    let line = state_line(&w, "after the stock states mild steel");
    assert!(line.contains("document None") && line.contains("in force Some(MildSteel)"), "{line}");
    let t = read(&w, "DR");
    assert_eq!((t.rpm, t.feed), (1500.0, 120.0), "the mild steel row runs, from the stock alone");
    assert_eq!(cutting_rows::row_of(&w, &t), Some(STEEL_ROW));
    let s = cutting::suggest(&w, "Drill1").expect("a suggestion on the stock's material");
    assert_eq!(s.material, WorkMaterial::MildSteel);
    assert!(s.hole.is_some(), "a drill suggestion is per revolution");

    // Undo puts the tool back; clearing the stock states nothing again.
    assert!(h.undo(&w));
    state_line(&w, "after undo");
    assert_eq!((read(&w, "DR").rpm, read(&w, "DR").feed), (6600.0, 630.0));
}

#[test]
fn a_tool_added_after_the_stock_states_its_material_runs_that_row() {
    let (w, mut h) = doc_with("DR", drill(), "Drill", "Drill1");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    state_line(&w, "stock steel");
    h.execute(&w, AddTool::new(&w, "DR2", drill()).expect("a second drill"));
    assert_eq!((read(&w, "DR2").rpm, read(&w, "DR2").feed), (1500.0, 120.0), "no operation yet: the active setup's material");
}

#[test]
fn an_end_mill_pocket_suggestion_reads_the_stock_material() {
    let tool = Tool { tool_material: Some(ToolMaterial::Carbide), ..catalog_tool("EM-0600-4FL") };
    let (w, mut h) = doc_with("EM", tool.clone(), "2D Pocket", "Pocket1");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    state_line(&w, "stock steel");
    let s = cutting::suggest(&w, "Pocket1").expect("a milling suggestion on the stock's material");
    let flutes = tool.flutes.expect("flutes");
    let want = cutting::compute("EM", &tool, flutes, ToolMaterial::Carbide, WorkMaterial::MildSteel, None, None).expect("table");
    assert_eq!((s.material, s.rpm, s.feed), (WorkMaterial::MildSteel, want.rpm, want.feed));
    // The document's other material does not outvote the stock's.
    h.execute(&w, SetWorkMaterial::new(&w, Some(WorkMaterial::Brass)).expect("brass document"));
    state_line(&w, "document brass");
    assert_eq!(cutting::suggest(&w, "Pocket1").expect("still steel").material, WorkMaterial::MildSteel);
}

fn lathe() -> Machine {
    Machine {
        model: "TestBench lathe".into(),
        vendor: "Camcraft Testbench".into(),
        kind: Some("lathe".into()),
        spindle_min: Some(25.0),
        spindle_max: Some(12000.0),
        coolants: vec![Coolant { name: "Flood".into(), m_code: "M8".into() }],
        ..Default::default()
    }
}

#[test]
fn a_turning_suggestion_reads_the_stock_material() {
    let w = new_world();
    let mut h = History::default();
    h.execute(&w, LoadMachine::new(&w, "lathe.mch".into(), Some(lathe())).expect("lathe"));
    h.execute(&w, SetStock::new(&w, StockShape::Cylinder { diameter: 34.0, height: 84.0 }, Default::default()).expect("bar"));
    let insert = Tool { tool_material: Some(ToolMaterial::Carbide), ..catalog_tool("TN-1600-0R8") };
    h.execute(&w, AddTool::new(&w, "TN", insert).expect("insert"));
    let params = OpParams::Facing {
        tolerance: 0.05,
        clearance_z: Height::fixed(25.0),
        top_z: Height::fixed(16.0),
        bottom_z: Height::fixed(14.0),
        stepdown: 0.5,
        feed: 150.0,
        plunge_feed: 80.0,
        picks: Default::default(),
    };
    h.execute(&w, CreateOperation::new(&w, "F1", "TN", SrcRef::Stock, params).expect("facing"));
    state_line(&w, "before");
    assert!(cutting::suggest(&w, "F1").is_err(), "no material anywhere");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    state_line(&w, "stock steel");
    let s = cutting::suggest(&w, "F1").expect("a turning suggestion");
    assert!(s.turning.is_some(), "turning, not milling");
    assert_eq!(s.material, WorkMaterial::MildSteel);
    assert!((s.vc - 170.0).abs() < 1e-9, "carbide on mild steel: the window's middle, {}", s.vc);
}

#[test]
fn the_power_check_reads_the_stock_material() {
    let tool = catalog_tool("EM-0400-2FL");
    let w = new_world();
    let mut h = History::default();
    h.execute(&w, AddTool::new(&w, "EM", tool).expect("tool"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    let face = OpParams::Face {
        floor_stock: 0.0,
        holes: Default::default(),
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        stepover: 3.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(19.5),
        top_z: Some(Height::fixed(20.0)),
        stepdown: Some(0.5),
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    };
    h.execute(&w, CreateOperation::new(&w, "Face1", "EM", SrcRef::Stock, face).expect("face"));
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("generate"));
    let weak = Machine { model: "Weak".into(), spindle_power: Some(0.05), ..Default::default() };
    state_line(&w, "no material");
    assert!(check_document(&w, &weak).expect("checks").is_ok(), "no material: no claim");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu stock"));
    state_line(&w, "stock aluminium");
    let c = check_document(&w, &weak).expect("checks");
    assert_eq!(c.problems.len(), 1, "{:?}", c.problems);
    assert!(c.problems[0].starts_with("Face1: spindle power estimated"), "{:?}", c.problems);
}

/// Two setups, one tool, a pocket in each; only Setup2's stock states a material.
fn two_setups() -> (World, History) {
    let tool = Tool { cutting: vec![STEEL_ROW], ..catalog_tool("EM-0600-4FL") };
    let (w, mut h) = doc_with("T", tool, "2D Pocket", "Pocket1");
    h.execute(&w, CreateSetup::new(&w, None, None).expect("Setup1"));
    h.execute(&w, CreateSetup::new(&w, Some("Setup2"), None).expect("Setup2"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock 2"));
    let params = seed_params(KindInfo::ALL.iter().position(|k| k.label == "2D Pocket").expect("kind"));
    h.execute(&w, CreateOperation::new(&w, "Pocket2", "T", SrcRef::Stock, params).expect("op 2"));
    (w, h)
}

#[test]
fn one_tool_in_two_materials_is_refused_by_name_unless_an_operation_states_its_own_speed() {
    let (w, mut h) = two_setups();
    assert!(shared_tool_rows::problems(&w).is_empty(), "no material states anything yet");
    let before = (read(&w, "T").rpm, read(&w, "T").feed);
    let cmd = SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel on Setup2");
    assert_eq!(cmd.seeded_tools(), 0, "the tool's operations differ: it keeps its numbers");
    h.execute(&w, cmd);
    eprintln!("Pocket1 in force {:?}, Pocket2 in force {:?}", stock_material::in_force(&w, Some("Setup1")), stock_material::in_force(&w, Some("Setup2")));
    assert_eq!((read(&w, "T").rpm, read(&w, "T").feed), before);
    let said = shared_tool_rows::problems(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("tool T has one spindle speed") && said[0].contains("Pocket1") && said[0].contains("Pocket2"), "{said:?}");
    // Pocket2 states its own speed: the tool's speed is not its word.
    h.execute(
        &w,
        camcraft_app::commands::EditOperationParams::with_spindle_rpm(&w, "Pocket2", Some(3000.0)).expect("own speed"),
    );
    assert!(shared_tool_rows::problems(&w).is_empty());
}

#[test]
fn retargeting_an_operation_reads_the_material_of_its_setup() {
    let (w, mut h) = doc_with("DR", drill(), "Drill", "Drill1");
    h.execute(&w, AddTool::new(&w, "DR2", drill()).expect("second drill"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    state_line(&w, "stock steel");
    let cmd = EditOperationLinks::new(&w, "Drill1", Some("DR2"), None).expect("retarget");
    h.execute(&w, cmd);
    let op = model::find_by_name(&w, "Drill1").and_then(|e| model::operation_of(&w, &e)).expect("op");
    assert_eq!(op.tool, "DR2");
    let feed = cutting::feed_of(&op.params).or_else(|| camcraft_app::cutting_hole::hole_feed(&op.params));
    assert_eq!(feed, Some(120.0), "the new tool's mild steel row feeds the drill");
}
