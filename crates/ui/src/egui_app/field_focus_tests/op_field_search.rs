//! #6443: the command search lists a few fields of the OPEN operation
//! (Stepdown, Break-through); a pick opens the section, focuses the field
//! and leaves its value as it was.
//! Provenance: our own tests over our own egui pages; no HSMWorks material.

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{KindInfo, OpParams, OpType};

use crate::egui_app::dialog_tests::{page, pocket};
use crate::egui_app::layout::field_find;
use crate::egui_app::op_tabs::{SEC_HEIGHTS, SEC_PASSES};
use crate::egui_app::panes::{search_hits, search_run};
use crate::egui_app::test_harness::Harness;
use crate::state::State;

type H = Harness<'static, State>;

fn retype(state: &mut State, ty: OpType) {
    let k = KindInfo::ALL.iter().position(|k| k.ty == ty).expect("the kind");
    state.op_ui.params = crate::operations::retype(&state.op_ui.params, k);
}

/// A catalog tool that fits `ty`.
fn tool_for(ty: OpType) -> String {
    let mut scratch = State::new();
    for (name, tool) in camcraft_app::tools::catalog() {
        scratch.history.execute(&scratch.world, camcraft_app::commands::AddTool::new(&scratch.world, name, tool).expect("tool"));
    }
    let info = KindInfo::ALL.iter().find(|k| k.ty == ty).expect("the kind");
    camcraft_app::operation::tool_gate::fitting_tools(&scratch.world, info).last().cloned().expect("a fitting tool")
}

fn open(ty: OpType, tab: usize) -> H {
    let mut state = crate::egui_app::dialog_tests::opened_with(pocket(Entry3D::Plunge), &tool_for(ty));
    retype(&mut state, ty);
    state.op_tab = tab;
    let mut h = page(state);
    h.run();
    h
}

fn focused(h: &H) -> Option<(Role, String)> {
    let out = std::cell::RefCell::new(None);
    let _ = h
        .query_all_by(|n| {
            if n.is_focused() {
                *out.borrow_mut() = Some((n.role(), n.value().unwrap_or_default()));
            }
            false
        })
        .count();
    out.into_inner()
}

/// Pick the first field result of `query` the way the search does.
fn pick(h: &mut H, query: &str) {
    let hit = search_hits(h.state(), query).into_iter().find(|x| x.field.is_some()).expect("a field result");
    assert!(search_run(h.state_mut(), &hit));
    let ctx = h.ctx.clone();
    field_find::request(&ctx, hit.field.map(|f| f.label).unwrap_or_default());
    h.run_steps(4);
}

#[test]
fn the_search_lists_the_fields_of_the_open_operation_only() {
    let h = open(OpType::Pocket, SEC_PASSES);
    let found = search_hits(h.state(), "stepdown");
    let f = found.first().and_then(|x| x.field).expect("Stepdown is listed first");
    assert_eq!((f.label, f.section), ("Stepdown", SEC_HEIGHTS));
    assert_eq!(found[0].path, "Operation › Heights");
    assert!(search_hits(h.state(), "break-through").iter().all(|x| x.field.is_none()), "a pocket has no break-through");
    let none = State::new();
    assert!(search_hits(&none, "stepdown").iter().all(|x| x.field.is_none()), "no open operation, no field rows");
}

#[test]
fn switching_the_operation_replaces_the_rows() {
    let mut h = open(OpType::Pocket, SEC_PASSES);
    assert!(search_hits(h.state(), "stepdown").iter().any(|x| x.field.is_some()));
    retype(h.state_mut(), OpType::Drill);
    let drill = search_hits(h.state(), "break");
    assert!(drill.iter().any(|x| x.field.map(|f| f.label) == Some("Break-through")), "{drill:?}");
    assert!(search_hits(h.state(), "stepdown").iter().all(|x| x.field.is_none()), "the pocket's row is gone");
}

#[test]
fn a_pick_opens_heights_and_focuses_stepdown_without_a_change() {
    let mut h = open(OpType::Pocket, SEC_PASSES);
    let before = format!("{:?}", h.state().op_ui.params);
    pick(&mut h, "stepdown");
    assert_eq!(h.state().op_tab, SEC_HEIGHTS);
    assert_eq!(focused(&h), Some((Role::SpinButton, "1.0".to_owned())), "the Stepdown field has the focus");
    assert_eq!(format!("{:?}", h.state().op_ui.params), before, "the value is as it was");
    assert!(h.state().pending.is_empty(), "a pick queues no command");
    assert_eq!(field_find::open_requests(&h.ctx), 0, "the request is used up");
}

#[test]
fn a_pick_on_a_face_opens_heights_and_shows_the_staged_depths_choice() {
    let mut h = open(OpType::Face, SEC_PASSES);
    let before = format!("{:?}", h.state().op_ui.params);
    pick(&mut h, "stepdown");
    assert_eq!(h.state().op_tab, SEC_HEIGHTS);
    assert!(h.query_by_label_contains("Stage down to Cut Z").is_some(), "the staged-depths choice shows");
    assert_eq!(format!("{:?}", h.state().op_ui.params), before, "the value is as it was");
    h.run_steps(8);
    assert_eq!(field_find::open_requests(&h.ctx), 0, "an unused request goes stale and is dropped");
}

#[test]
fn a_pick_on_a_drill_focuses_break_through_and_changes_nothing() {
    let mut h = open(OpType::Drill, SEC_PASSES);
    assert!(matches!(h.state().op_ui.params, OpParams::Drill { break_through: None, .. }));
    let before = format!("{:?}", h.state().op_ui.params);
    pick(&mut h, "break-through");
    assert_eq!(h.state().op_tab, SEC_HEIGHTS);
    assert!(matches!(focused(&h), Some((Role::CheckBox, _))), "on Default the toggle is the control: {:?}", focused(&h));
    assert_eq!(format!("{:?}", h.state().op_ui.params), before, "the value is as it was");
}
