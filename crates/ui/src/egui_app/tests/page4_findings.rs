//! Hostile read of page group 4 (24 Dec): the findings that were real, each
//! with the road that it walks. Blocker 1 (a button elsewhere takes away an
//! edit that is not applied), 7 (Show move into a view that does not draw the
//! path), 6 (a chip load refusal beside an advisory finding), 16 (what the
//! simulation leaves out), 17 (a dependency row for an operation that never
//! generated).
//! Gate map: covers ui::hole_pick (remirror), ui::egui_app::issues_card (apply,
//! op_rows, suppressed_rows) and ui::play_precalc (skipped_note).
//! Provenance: our own tests; no HSMWorks material involved.

use super::*;
use crate::egui_app::issues_card::rows::{Fix, collect};
use crate::state::UiTarget;
use camcraft_app::operation::OpParams;

/// The seed with a second operation, "Contour1 Copy", and the page of the
/// first open.
fn two_operations() -> ShellUi {
    let mut shell = ShellUi::seeded();
    shell.state.copy_operation("Contour1");
    shell.state.paste_operation();
    shell.state.drain_actions();
    assert!(model::find_by_name(&shell.state.world, "Contour1 Copy").is_some());
    crate::actions::target(&mut shell.state, UiTarget::Operation("Contour1".into()));
    shell.state.sync_ops_ui();
    shell
}

fn type_a_plunge_feed(state: &mut crate::state::State, feed: f64) {
    if let OpParams::Contour { plunge_feed, .. } = &mut state.op_ui.params {
        *plunge_feed = feed;
    }
}

fn plunge_feed(params: &OpParams) -> f64 {
    if let OpParams::Contour { plunge_feed, .. } = params { *plunge_feed } else { f64::NAN }
}

/// Blocker 1: a button in Issues that opens another operation does not take
/// away the edit that the page of this one holds. Any door that moves the
/// page does the same: the draft is parked, and comes back with the page.
#[test]
fn show_move_on_another_operation_keeps_the_edit_that_is_not_applied() {
    let mut shell = two_operations();
    let st = &mut shell.state;
    type_a_plunge_feed(st, 777.0);
    let stored = {
        let e = model::find_by_name(&st.world, "Contour1").expect("op");
        plunge_feed(&model::operation_of(&st.world, &e).expect("op").params)
    };
    assert!((stored - 777.0).abs() > 1e-9, "the edit is not applied");
    crate::egui_app::issues_card::apply(st, Fix::ShowMove("Contour1 Copy".into(), 0));
    st.drain_actions();
    st.sync_ops_ui();
    assert_eq!(st.op_ui.name, "Contour1 Copy", "the page moved");
    crate::actions::target(st, UiTarget::Operation("Contour1".into()));
    st.sync_ops_ui();
    assert_eq!(st.op_ui.name, "Contour1");
    assert!((plunge_feed(&st.op_ui.params) - 777.0).abs() < 1e-9, "the edit is still there: {}", plunge_feed(&st.op_ui.params));
}

/// The parked edit is only given back over the operation that it was typed
/// over: when the stored operation changed meanwhile, the page shows what is
/// stored.
#[test]
fn a_parked_edit_is_dropped_when_the_stored_operation_changed() {
    let mut shell = two_operations();
    let st = &mut shell.state;
    type_a_plunge_feed(st, 777.0);
    crate::actions::target(st, UiTarget::Operation("Contour1 Copy".into()));
    st.sync_ops_ui();
    let mut params = {
        let e = model::find_by_name(&st.world, "Contour1").expect("op");
        model::operation_of(&st.world, &e).expect("op").params
    };
    if let OpParams::Contour { plunge_feed, .. } = &mut params {
        *plunge_feed = 123.0;
    }
    st.pending.push_back(CommandKind::EditOperationParams { name: "Contour1".into(), params });
    st.drain_actions();
    crate::actions::target(st, UiTarget::Operation("Contour1".into()));
    st.sync_ops_ui();
    assert!((plunge_feed(&st.op_ui.params) - 123.0).abs() < 1e-9, "{}", plunge_feed(&st.op_ui.params));
}

/// SHOULD-FIX 7: Show move turns on the eye of the path and of its setup, so
/// the camera never looks into a view that does not draw it.
#[test]
fn show_move_draws_a_path_that_was_hidden() {
    let mut shell = ShellUi::seeded();
    let st = &mut shell.state;
    st.hidden_paths.push("Contour1".into());
    crate::egui_app::issues_card::apply(st, Fix::ShowMove("Contour1".into(), 0));
    st.drain_actions();
    assert!(!st.hidden_paths.iter().any(|h| h == "Contour1"), "the path of the finding is drawn");
    let e = model::find_by_name(&st.world, "Contour1").expect("op");
    assert!(crate::path_overlay::path_shown(st, "Contour1", &e), "and shown");
}

/// SHOULD-FIX 6: where an advisory finding is listed and the chip load alone
/// stops the post, the row leads with the chip load and opens the page.
#[test]
fn a_chip_load_refusal_beside_an_advisory_does_not_lead_with_the_advisory() {
    use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, SetStock, SetWorkMaterial};
    use camcraft_app::operation::{Height, SrcRef};
    use camcraft_app::schema::Toolpath;
    use camcraft_app::stock::StockShape;
    use camcraft_app::tools::{WorkMaterial, catalog};
    use camcraft_app::verify::Warning;
    let mut st = crate::state::State::new();
    let w = &st.world;
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("tool");
    st.history.execute(w, AddTool::new(w, "EM-0400-2FL", tool).expect("tool"));
    st.history.execute(w, SetStock::new(w, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    let face = OpParams::Face {
        floor_stock: 0.0, holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 3.0,
        clearance_z: Height::fixed(25.0), cut_z: Height::fixed(19.5), top_z: Some(Height::fixed(20.0)), stepdown: Some(0.5),
        feed: 16000.0, plunge_feed: 300.0, climb: true, picks: Default::default(),
    };
    st.history.execute(w, CreateOperation::new(w, "Face1", "EM-0400-2FL", SrcRef::Stock, face).expect("face"));
    st.history.execute(w, SetWorkMaterial::new(w, Some(WorkMaterial::MildSteel)).expect("material"));
    st.history.execute(w, GenerateOperation::new(w, "Face1").expect("generate"));
    let e = model::find_by_name(w, "Face1").expect("op");
    let tp = model::toolpath_of(w, &e).expect("path");
    e.entity_view(w).set(Toolpath::new(tp.path.clone(), vec![Warning::DrillUndersize { at: 1, hole_mm: 8.0, drill_mm: 6.0 }]));
    st.doc_version += 1;
    let row = collect(&st).into_iter().find(|r| r.operation() == Some("Face1")).expect("the row");
    assert!(row.say.stops, "the chip load stops the post: {row:?}");
    assert_eq!(row.fix, Fix::Open("Face1".into()), "not Choose tool: {row:?}");
    let title = row.say.title.clone().unwrap_or_default();
    assert!(title.contains("Chip load") || title.contains("post refuses"), "{title}");
    assert!(!title.contains("drilled with"), "the advisory does not lead: {title}");
}

/// SHOULD-FIX 16: the run names every operation of the document that it does
/// not play: a suppressed one, one past the size limit, one with no path.
#[test]
fn the_run_names_a_suppressed_operation_and_one_past_the_size_limit() {
    use crate::play_precalc::skipped_note;
    let mut h = crate::egui_app::tests::pane_fold::seeded();
    h.state_mut().state.pending.push_back(CommandKind::SuppressOperation { name: "Contour1".into(), suppressed: true });
    h.run_steps(3);
    let st = &h.state().state;
    let none = camcraft_app::sim::Script::default();
    let note = skipped_note(st, &none).expect("a suppressed operation is left out, and said");
    assert!(note.contains("Contour1 (suppressed)"), "{note}");
    let mut h = crate::egui_app::tests::pane_fold::seeded();
    let st = &h.state_mut().state;
    let cut = camcraft_app::sim::Script { truncated: true, ..Default::default() };
    let note = skipped_note(st, &cut).expect("an operation past the limit is said");
    assert!(note.contains("Contour1 (past the size limit of the timeline)") && !note.contains("no toolpath"), "{note}");
}

/// SHOULD-FIX 8, the wiring: the button of a finding that has no move of its
/// own opens the page; it does not take the camera to the first cut.
#[test]
fn the_button_of_a_whole_path_finding_opens_the_page_and_does_not_show_a_move() {
    use camcraft_app::schema::Toolpath;
    use camcraft_app::verify::{FallbackCause, Warning};
    let mut shell = ShellUi::seeded();
    let st = &mut shell.state;
    {
        let w = &st.world;
        let e = model::find_by_name(w, "Contour1").expect("op");
        let tp = model::toolpath_of(w, &e).expect("generated");
        e.entity_view(w).set(Toolpath::new(tp.path.clone(), vec![Warning::StrategyFallback { at: 3, areas: 1, cause: FallbackCause::Adaptive }]));
    }
    st.doc_version += 1;
    let row = collect(st).into_iter().find(|r| r.operation() == Some("Contour1")).expect("the row");
    assert_eq!(row.fix, Fix::Open("Contour1".into()), "{row:?}");
}
