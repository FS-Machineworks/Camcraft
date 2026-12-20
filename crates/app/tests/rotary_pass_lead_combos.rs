//! #7479 slice A with main's other Rotary Parallel options, through the
//! document, on the rotary suite's laid bar (`common::rotary_bar`: wall
//! r6 over x -16..-2, a shoulder cone to x 2, the neck r5 to x 16):
//! - "Do not touch" (#7407): a lead that would come within the clearance
//!   of a protected face is not written, by name; its pass keeps its
//!   plunge, and the program generates and passes the post gate. Before
//!   the leads read the items, the generation's full-tool proof refused
//!   the whole operation instead.
//! - With a stock to leave (#7477) the same, at the clearance plus the
//!   allowance.
//! - A tool that is not centre-cutting is refused by the centre-cutting
//!   guard with the lead on exactly as with it off.
//!
//! Gate map (#7479): covers app::operation (generate, rotary_pass_lead),
//! motion::multiaxis::rotary_lead_posed, sim::verify (avoid).
//!
//! Provenance: our own fixtures over our own commands; no vendor
//! material.

mod common;

use camcraft_app::cl::Toolpath;
use camcraft_app::commands::{AddTool, EditOperationParams, GenerateOperation, History, SetOperationDoNotTouch};
use camcraft_app::geometry::Triangle;
use camcraft_app::model;
use camcraft_app::multiaxis::RotaryLead;
use camcraft_app::operation::{self, DoNotTouch, FeatureSel, GeoSel, OpParams};
use camcraft_app::tools::{catalog, Tool};
use flecs_ecs::prelude::World;

use common::rotary_bar::{world_for, Kind};

fn set(world: &World, lead: RotaryLead, leave: f64) {
    let e = model::find_by_name(world, "OP").expect("op");
    let mut params = model::operation_of(world, &e).expect("operation").params.clone();
    let OpParams::RotaryParallel { pass_lead, stock_to_leave, .. } = &mut params else { panic!("a Rotary Parallel op") };
    (*pass_lead, *stock_to_leave) = (lead, leave);
    let mut h = History::default();
    h.execute(world, EditOperationParams::new(world, "OP", params).expect("edit"));
}

fn run_with(world: &World, tool: &str) -> Result<Toolpath, String> {
    let e = model::find_by_name(world, "OP").expect("op");
    let mut op = model::operation_of(world, &e).expect("operation");
    op.tool = tool.into();
    operation::generate(world, &op, "OP").map(|(p, _)| p).map_err(|e| e.to_string())
}

/// The shoulder cone's faces (x -2..2) on the +y side.
fn shoulder(world: &World) -> Vec<GeoSel> {
    let e = model::find_by_name(world, "bar").expect("bar");
    let tris = model::facets_of(world, &e).expect("facets");
    let near = |t: &Triangle| [t.a, t.b, t.c].iter().all(|p| p.x >= -2.0 - 1e-6 && p.x <= 2.0 + 1e-6 && p.y > 1.0);
    let picks: Vec<GeoSel> = model::features_of(world, &e)
        .expect("features")
        .faces
        .iter()
        .filter(|f| !f.facets.is_empty() && f.facets.iter().all(|&i| near(&tris[i as usize])))
        .map(|f| GeoSel { entity: "bar".into(), feature: FeatureSel::Face(f.id) })
        .collect();
    assert!(!picks.is_empty(), "the shoulder has faces on +y");
    picks
}

#[test]
fn a_lead_by_a_protected_shoulder_keeps_its_plunge_and_the_program_keeps_the_clearance() {
    for (leave, clear) in [(0.0, "0.500"), (0.4, "0.900")] {
        let world = world_for(Kind::Parallel);
        let mut h = History::default();
        let dnt = DoNotTouch { clearance: 0.5, picks: shoulder(&world) };
        h.execute(&world, SetOperationDoNotTouch::new(&world, "OP", dnt).expect("the kind takes 'Do not touch'"));
        // A 2 mm lead swings into the clearance by the shoulder; 1 mm does not.
        set(&world, RotaryLead::Tangential { radius: 2.0 }, leave);
        let path = run_with(&world, "BN-0600").unwrap_or_else(|e| panic!("s = {leave}: generates: {e}"));
        let kept: Vec<_> = path.notes.iter().filter(|n| n.contains("keeps its")).collect();
        assert!(!kept.is_empty(), "s = {leave}: a lead by the shoulder is refused: {:?}", path.notes);
        let words = format!("inside the {clear} mm clearance of 'Do not touch' bar face");
        assert!(kept.iter().all(|n| n.contains("tangential lead-in is not written") && n.contains(&words)), "{kept:?}");
        let summary = path.notes.iter().find(|n| n.contains("tangential leads of 2.000 mm")).expect("the lead summary");
        assert!(!summary.contains(" 0 lead-ins"), "the other leads are written: {summary}");
        // The post gate reads the cached program against the same items.
        h.execute(&world, GenerateOperation::new(&world, "OP").expect("generate"));
        let problems = operation::avoid::live_avoid_problems(&world);
        assert!(problems.is_empty(), "s = {leave}: the post gate finds nothing: {problems:?}");
        set(&world, RotaryLead::Tangential { radius: 1.0 }, leave);
        let small = run_with(&world, "BN-0600").expect("the 1 mm lead generates");
        assert!(!small.notes.iter().any(|n| n.contains("keeps its")), "s = {leave}: {:?}", small.notes);
    }
}

#[test]
fn a_tool_that_is_not_centre_cutting_is_refused_with_the_lead_as_without_it() {
    let world = world_for(Kind::Parallel);
    let t = catalog().into_iter().find(|(n, _)| *n == "BN-0600").map(|(_, t)| t).expect("catalog ball");
    let mut h = History::default();
    h.execute(&world, AddTool::new(&world, "NC", Tool { center_cutting: false, ..t }).expect("tool"));
    let off = run_with(&world, "NC").expect_err("the guard refuses the bare program");
    set(&world, RotaryLead::Tangential { radius: 1.0 }, 0.0);
    assert!(run_with(&world, "BN-0600").is_ok(), "the centre-cutting ball takes the lead");
    let on = run_with(&world, "NC").expect_err("the guard refuses the led program");
    assert!(on.contains("the tool is not centre-cutting"), "{on}");
    assert_eq!(on, off, "the lead changes nothing the guard reads");
}
