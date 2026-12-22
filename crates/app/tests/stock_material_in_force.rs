//! #8143: an operation reads the material in force for its setup - the
//! setup stock's, else the document's (`stock_material::in_force`) - for
//! every cutting-data read: the spindle speed an operation runs (the tool's
//! row for that material, read for each operation), the suggestion of each
//! tool family (drill, end mill, turning) and the machine's power check. Each test prints
//! the state it set (stock, document, in force) before it asserts.
//!
//! Gate map: covers app::cutting (suggest), app::cutting_rows
//! (rpm_in, row_of), app::posting (posted_rpm_in), app::commands
//! (SetStockMaterial), app::machine (power check).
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

    let (tool_before, op_before) = (read(&w, "DR"), op_of(&w, "Drill1"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    let line = state_line(&w, "after the stock states mild steel");
    assert!(line.contains("document None") && line.contains("in force Some(MildSteel)"), "{line}");
    let t = read(&w, "DR");
    assert_eq!(t, tool_before, "nothing on the tool entity moves: each operation reads its row");
    let op = op_of(&w, "Drill1");
    assert_eq!(camcraft_app::cutting_rows::rpm_in(&w, op.setup.as_deref(), &t), 1500.0, "the mild steel row's speed");
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &op, &t), 1500.0, "the S word of the post");
    assert_eq!(cutting_rows::row_of(&w, &t), Some(STEEL_ROW));
    let s = cutting::suggest(&w, "Drill1").expect("a suggestion on the stock's material");
    assert_eq!(s.material, WorkMaterial::MildSteel);
    assert!(s.hole.is_some(), "a drill suggestion is per revolution");

    // Undo restores the whole tool and the whole operation.
    assert!(h.undo(&w));
    state_line(&w, "after undo");
    assert_eq!((read(&w, "DR"), op_of(&w, "Drill1").params), (tool_before.clone(), op_before.params.clone()));
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &op_of(&w, "Drill1"), &read(&w, "DR")), 6600.0);
}

fn op_of(w: &World, n: &str) -> camcraft_app::schema::Operation {
    model::find_by_name(w, n).and_then(|e| model::operation_of(w, &e)).expect("op")
}

#[test]
fn an_operation_that_states_its_own_speed_keeps_it_through_material_changes_and_undo() {
    let (w, mut h) = doc_with("DR", drill(), "Drill", "Drill1");
    h.execute(&w, camcraft_app::commands::EditOperationParams::with_spindle_rpm(&w, "Drill1", Some(3000.0)).expect("own speed"));
    let (tool0, op0) = (read(&w, "DR"), op_of(&w, "Drill1"));
    for m in [WorkMaterial::MildSteel, WorkMaterial::Aluminium6061, WorkMaterial::MildSteel] {
        h.execute(&w, SetStockMaterial::new(&w, Some(m)).expect("stock material"));
        state_line(&w, "stock material set");
        let (t, op) = (read(&w, "DR"), op_of(&w, "Drill1"));
        assert_eq!(op.spindle_rpm, Some(3000.0), "{m:?}: the typed speed stays");
        assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &op, &t), 3000.0, "{m:?}");
    }
    for _ in 0..3 {
        assert!(h.undo(&w));
    }
    assert_eq!((read(&w, "DR"), op_of(&w, "Drill1")), (tool0, op0), "undo restores the tool and the operation exactly");
}

/// Two setups, one tool with a steel row and an aluminium row; Setup1's
/// stock is aluminium, Setup2's is steel.
fn two_setups() -> (World, History) {
    let tool = Tool { cutting: vec![STEEL_ROW, CuttingRow::plain(Some(WorkMaterial::Aluminium6061), 9000.0, 700.0)], ..catalog_tool("EM-0600-4FL") };
    let (w, mut h) = doc_with("T", tool, "2D Pocket", "Pocket1");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu on Setup1"));
    h.execute(&w, CreateSetup::new(&w, None, None).expect("Setup1"));
    h.execute(&w, CreateSetup::new(&w, Some("Setup2"), None).expect("Setup2"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock 2"));
    let params = seed_params(KindInfo::ALL.iter().position(|k| k.label == "2D Pocket").expect("kind"));
    h.execute(&w, CreateOperation::new(&w, "Pocket2", "T", SrcRef::Stock, params).expect("op 2"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel on Setup2"));
    (w, h)
}

#[test]
fn one_tool_in_two_setups_runs_each_setups_row() {
    let (w, _h) = two_setups();
    let (p1, p2) = (op_of(&w, "Pocket1"), op_of(&w, "Pocket2"));
    eprintln!("Pocket1 setup {:?} in force {:?}; Pocket2 setup {:?} in force {:?}", p1.setup, stock_material::in_force(&w, p1.setup.as_deref()), p2.setup, stock_material::in_force(&w, p2.setup.as_deref()));
    let t = read(&w, "T");
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &p1, &t), 9000.0, "Setup1 is aluminium");
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &p2, &t), 1500.0, "Setup2 is steel");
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

fn stated_unknown_tool() -> Tool {
    let own = catalog_tool("EM-0600-4FL");
    let unknown = CuttingRow { stepdown: Some(2.0), ..CuttingRow::plain(None, own.rpm, own.feed) };
    Tool { tool_material: Some(ToolMaterial::Carbide), cutting: vec![unknown, ALU_ROW], ..own }
}

#[test]
fn apply_suggestion_writes_the_row_in_force_speed_and_feed_together() {
    // The document names aluminium (a row), the stock names steel (no row): the Unknown row is in force.
    let (w, mut h) = doc_with("EM", stated_unknown_tool(), "2D Pocket", "Pocket1");
    h.execute(&w, SetWorkMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu document"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    state_line(&w, "before Apply");
    let s = cutting::suggest(&w, "Pocket1").expect("a suggestion");
    h.execute(&w, camcraft_app::commands::ApplyCuttingData::new(&w, "Pocket1").expect("apply"));
    let (t, op) = (read(&w, "EM"), op_of(&w, "Pocket1"));
    eprintln!("suggestion {} rpm / {}; posted {} rpm; op feed {:?}", s.rpm, s.feed, camcraft_app::posting::posted_rpm_in(&w, &op, &t), cutting::feed_of(&op.params));
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &op, &t), s.rpm, "the S that posts is the suggestion's");
    assert_eq!(cutting::feed_of(&op.params), Some(s.feed));
    let row = cutting_rows::row_of(&w, &t).expect("the row in force");
    assert_eq!((row.rpm, row.feed), (s.rpm, s.feed), "S and F are written together in the row");
    assert!(camcraft_app::commands::ApplyCuttingData::new(&w, "Pocket1").is_err(), "a second Apply: it runs the suggestion");
}

#[test]
fn a_typed_operation_feed_stays_through_material_changes() {
    let tool = Tool { cutting: vec![STEEL_ROW, ALU_ROW], tool_material: Some(ToolMaterial::Carbide), ..catalog_tool("EM-0600-4FL") };
    let (w, mut h) = doc_with("EM", tool, "2D Pocket", "Pocket1");
    let mut p = op_of(&w, "Pocket1").params;
    if let OpParams::Pocket { feed, .. } = &mut p {
        *feed = 333.0;
    }
    h.execute(&w, camcraft_app::commands::EditOperationParams::new(&w, "Pocket1", p).expect("typed feed"));
    for m in [WorkMaterial::MildSteel, WorkMaterial::Aluminium6061, WorkMaterial::MildSteel] {
        h.execute(&w, SetStockMaterial::new(&w, Some(m)).expect("stock material"));
        let feed = cutting::feed_of(&op_of(&w, "Pocket1").params);
        eprintln!("{m:?}: feed {feed:?}");
        assert_eq!(feed, Some(333.0), "{m:?}: the typed feed stays");
    }
}

#[test]
fn a_row_speed_edit_stales_the_operation_and_a_feed_typed_for_another_speed_is_refused() {
    use camcraft_app::operation::OpStatus;
    let tool = Tool { cutting: vec![STEEL_ROW], tool_material: Some(ToolMaterial::Carbide), ..catalog_tool("EM-0400-2FL") };
    let w = new_world();
    let mut h = History::default();
    h.execute(&w, AddTool::new(&w, "EM", tool.clone()).expect("tool"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    let face = OpParams::Face {
        floor_stock: 0.0, holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 3.0,
        clearance_z: Height::fixed(25.0), cut_z: Height::fixed(19.5), top_z: Some(Height::fixed(20.0)), stepdown: Some(0.5),
        feed: 1200.0, plunge_feed: 300.0, climb: true, picks: Default::default(),
    };
    h.execute(&w, CreateOperation::new(&w, "Face1", "EM", SrcRef::Stock, face).expect("face"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    // The user types a feed chosen against the tool's own 12000 rpm.
    let mut p = op_of(&w, "Face1").params;
    if let OpParams::Face { feed, .. } = &mut p {
        *feed = 2000.0;
    }
    h.execute(&w, camcraft_app::commands::EditOperationParams::new(&w, "Face1", p).expect("typed feed"));
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("generate"));
    let status = |w: &World| camcraft_app::operation::status_of(w, &model::find_by_name(w, "Face1").expect("op"));
    assert_eq!(status(&w), OpStatus::Ok);
    let t = read(&w, "EM");
    let posted = camcraft_app::posting::posted_rpm_in(&w, &op_of(&w, "Face1"), &t);
    eprintln!("tool own {} rpm, posted {posted} rpm, feed 2000", t.rpm);
    // The steel row speed moves: the digest follows the speed that posts.
    let edited = cutting_rows::with_row_speed(&t, Some(WorkMaterial::MildSteel), 1200.0, None);
    h.execute(&w, camcraft_app::commands::ChangeTool::new(&w, "EM", edited).expect("row edit"));
    assert_eq!(status(&w), OpStatus::Stale, "a posted speed that moved reads out of date");
    // The pair the post would write: feed 2000 at the row's speed over the table's chip load.
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("regenerate"));
    let weak = Machine { model: "Any".into(), ..Default::default() };
    let c = check_document(&w, &weak).expect("checks");
    assert!(c.problems.iter().any(|p| p.starts_with("Face1: feed 2000 at 1200 rpm") && p.contains("mm/tooth")), "{:?}", c.problems);
}

/// A generated Face on the 4 mm two-flute cutter with a steel and an aluminium row (v3 probes N1 and N8a).
fn face_world(feed: f64) -> (World, History) {
    let tool = Tool { cutting: vec![STEEL_ROW, ALU_ROW], tool_material: Some(ToolMaterial::Carbide), ..catalog_tool("EM-0400-2FL") };
    let w = new_world();
    let mut h = History::default();
    h.execute(&w, AddTool::new(&w, "EM", tool).expect("tool"));
    h.execute(&w, SetStock::new(&w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    let face = OpParams::Face {
        floor_stock: 0.0, holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 3.0,
        clearance_z: Height::fixed(25.0), cut_z: Height::fixed(19.5), top_z: Some(Height::fixed(20.0)), stepdown: Some(0.5),
        feed, plunge_feed: 300.0, climb: true, picks: Default::default(),
    };
    h.execute(&w, CreateOperation::new(&w, "Face1", "EM", SrcRef::Stock, face).expect("face"));
    (w, h)
}

fn status_of(w: &World, n: &str) -> camcraft_app::operation::OpStatus {
    camcraft_app::operation::status_of(w, &model::find_by_name(w, n).expect("op"))
}

#[test]
fn a_document_material_change_keeps_a_typed_feed_and_is_stale_and_checked() {
    use camcraft_app::operation::OpStatus;
    let (w, mut h) = face_world(2000.0);
    h.execute(&w, SetWorkMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu document"));
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("generate"));
    state_line(&w, "document aluminium, feed 2000 typed, generated");
    assert_eq!(status_of(&w, "Face1"), OpStatus::Ok);
    h.execute(&w, SetWorkMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel document"));
    let (t, op) = (read(&w, "EM"), op_of(&w, "Face1"));
    eprintln!("document steel: tool.rpm {}, posted {}, status {:?}", t.rpm, camcraft_app::posting::posted_rpm_in(&w, &op, &t), status_of(&w, "Face1"));
    assert_eq!(cutting::feed_of(&op.params), Some(2000.0), "the typed feed stays");
    assert_eq!(status_of(&w, "Face1"), OpStatus::Stale, "the posted speed moved with no tool.rpm difference: the stamp follows it");
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("regenerate"));
    let c = check_document(&w, &Machine { model: "Any".into(), ..Default::default() }).expect("checks");
    assert!(c.problems.iter().any(|p| p.starts_with("Face1: feed 2000 at 1500 rpm") && p.contains("mm/tooth")), "{:?}", c.problems);
}

#[test]
fn a_row_speed_edit_on_the_document_material_is_stale_and_checked() {
    use camcraft_app::operation::OpStatus;
    let (w, mut h) = face_world(1200.0);
    h.execute(&w, SetWorkMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel document"));
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("generate"));
    assert_eq!(status_of(&w, "Face1"), OpStatus::Ok);
    let t = read(&w, "EM");
    let typo = cutting_rows::with_row_speed(&t, Some(WorkMaterial::MildSteel), 150.0, None);
    h.execute(&w, camcraft_app::commands::ChangeTool::new(&w, "EM", typo).expect("row edit"));
    let (t, op) = (read(&w, "EM"), op_of(&w, "Face1"));
    eprintln!("document steel, row 150: tool.rpm {}, posted {}, status {:?}", t.rpm, camcraft_app::posting::posted_rpm_in(&w, &op, &t), status_of(&w, "Face1"));
    assert_eq!(camcraft_app::posting::posted_rpm_in(&w, &op, &t), 150.0);
    assert_eq!(status_of(&w, "Face1"), OpStatus::Stale);
    h.execute(&w, GenerateOperation::new(&w, "Face1").expect("regenerate"));
    let c = check_document(&w, &Machine { model: "Any".into(), ..Default::default() }).expect("checks");
    assert!(c.problems.iter().any(|p| p.starts_with("Face1: feed 1200 at 150 rpm")), "{:?}", c.problems);
}

#[test]
fn a_drill_follows_the_materials_feed_and_a_typed_drill_feed_is_judged_per_revolution() {
    let (w, mut h) = doc_with("DR", Tool { cutting: vec![STEEL_ROW, CuttingRow::plain(Some(WorkMaterial::Aluminium6061), 5000.0, 700.0)], ..drill() }, "Drill", "Drill1");
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu stock"));
    let feeds = |w: &World| match op_of(w, "Drill1").params {
        OpParams::Drill { feed, plunge_feed, .. } => (feed, plunge_feed),
        other => panic!("not a drill: {other:?}"),
    };
    state_line(&w, "stock aluminium");
    // The drill carries the aluminium row's feed (as `seed_for_tool` gives a new drill).
    let mut p = op_of(&w, "Drill1").params;
    if let OpParams::Drill { feed, plunge_feed, .. } = &mut p {
        (*feed, *plunge_feed) = (700.0, 700.0);
    }
    h.execute(&w, camcraft_app::commands::EditOperationParams::new(&w, "Drill1", p).expect("seeded feed"));
    eprintln!("drill feeds on aluminium {:?}", feeds(&w));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel stock"));
    eprintln!("drill feeds on steel {:?}", feeds(&w));
    assert_eq!(feeds(&w), (120.0, 120.0), "the untyped drill feed and plunge follow the row");
    // A typed feed stays, and is judged at the posted speed (v3 probe N3b: 0.47 mm/rev).
    let mut p = op_of(&w, "Drill1").params;
    if let OpParams::Drill { feed, plunge_feed, .. } = &mut p {
        (*feed, *plunge_feed) = (650.0, 650.0);
    }
    h.execute(&w, camcraft_app::commands::EditOperationParams::new(&w, "Drill1", p).expect("typed"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::Aluminium6061)).expect("alu again"));
    h.execute(&w, SetStockMaterial::new(&w, Some(WorkMaterial::MildSteel)).expect("steel again"));
    assert_eq!(feeds(&w), (650.0, 650.0), "the typed drill feed stays");
    let (t, op) = (read(&w, "DR"), op_of(&w, "Drill1"));
    let said = camcraft_app::chip_pair::problem(&w, "Drill1", &op, &t, camcraft_app::posting::posted_rpm_in(&w, &op, &t));
    assert!(said.as_deref().is_some_and(|m| m.starts_with("Drill1: feed 650 at 1500 rpm") && m.contains("mm/rev")), "{said:?}");
}

#[test]
fn a_speed_written_with_an_unknown_row_stored_changes_that_row_alone() {
    let own = catalog_tool("EM-0600-4FL");
    let unknown = CuttingRow { stepdown: Some(2.0), ..CuttingRow::plain(None, 9500.0, 1800.0) };
    let t = Tool { rpm: 1500.0, feed: 120.0, cutting: vec![unknown, STEEL_ROW], ..own };
    let edited = cutting_rows::with_row_speed(&t, Some(WorkMaterial::Brass), 8000.0, None);
    let row = edited.cutting.iter().find(|r| r.is_unknown()).expect("the stored Unknown row");
    eprintln!("tool {}/{}; Unknown row after: {}/{}", edited.rpm, edited.feed, row.rpm, row.feed);
    assert_eq!((row.rpm, row.feed), (8000.0, 1800.0), "its own feed stays");
    assert_eq!((edited.rpm, edited.feed), (1500.0, 120.0), "the tool's numbers stay the document's seed");
}
