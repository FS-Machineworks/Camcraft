//! #5952 part 2: the Browser row menus are the kit's `NodeMenu::Items`.
//! The items keep the old menus' rows, order and disabled states; a pick
//! queues the same undoable command; a retype and a tool's Delete need a
//! second pick, and Enter on a fresh menu never answers a decision.
//! Gate map: covers ui::egui_app::browser_menu, tree_menu, fixture_menu.
//! Provenance: our own tests over the SolidCraft kit's Browser menus.

use std::collections::HashMap;

use super::*;
use crate::egui_app::browser_menu;
use crate::egui_app::browser_tree::Leaf;

fn row_of(state: &State, want: impl Fn(&Leaf) -> bool) -> (Vec<Leaf>, usize) {
    let (_, leaves) = panes::browser_rows(state);
    let ix = leaves.iter().position(want).expect("the row stands in the tree");
    (leaves, ix)
}

fn labels(items: &[solidcraft_ui_kit::menu::Item]) -> Vec<String> {
    items.iter().map(|i| i.label.clone()).collect()
}

#[test]
fn the_operation_menu_keeps_its_rows_order_and_dark_rows() {
    let h = shell_harness();
    let state = &h.state().state;
    let (leaves, ix) = row_of(state, |l| matches!(l, Leaf::Op(n) if n == "Contour1"));
    let items = browser_menu::items(state, &leaves, ix);
    assert_eq!(
        labels(&items)[..11],
        [
            "Operation",
            "Rename operation",
            "Copy operation",
            "Paste operation",
            "Clear toolpath",
            "Delete operation (undoable)",
            "Suppress operation",
            "After: continue (click to change)",
            "Add pause (M0) after",
            "Add go home after",
            "Add optional stop (M1) after",
        ]
    );
    assert!(items[0].is_heading(), "the first row names the menu and runs nothing");
    let by = |label: &str| items.iter().find(|i| i.label == label && !i.is_heading()).expect(label);
    assert!(!by("Paste operation").enabled, "nothing copied: Paste is dark");
    assert!(by("Delete operation (undoable)").enabled && !by("Delete operation (undoable)").keep_open);
    let current = items.iter().find(|i| i.label.ends_with("(current)")).expect("the current kind is listed");
    assert!(!current.enabled, "the current kind is dark");
    let face = by("Face");
    assert!(face.enabled && face.keep_open, "a kind row arms its second pick and keeps the menu open");
}

#[test]
fn a_kind_row_needs_a_second_pick_and_a_dark_paste_queues_nothing() {
    let mut h = shell_harness();
    let (leaves, ix) = row_of(&h.state().state, |l| matches!(l, Leaf::Op(n) if n == "Contour1"));
    let face = (camcraft_app::operation::OpType::Face as usize).to_string();
    let state = &mut h.state_mut().state;
    state.tree_menu = browser_menu::target_of(&leaves, ix);
    let retyped = |s: &State| s.pending.iter().any(|c| matches!(c, CommandKind::ChangeOperationKind { .. }));
    browser_menu::pick(state, &leaves, ix, &face);
    assert!(!retyped(state), "the first pick queues nothing");
    assert!(state.tree_menu.is_some(), "and the menu stays");
    let items = browser_menu::items(state, &leaves, ix);
    let armed = items.iter().find(|i| i.label == "Confirm change to Face").expect("the armed row says so");
    assert!(!armed.keep_open, "the second pick closes the menu");
    browser_menu::pick(state, &leaves, ix, &face);
    assert!(retyped(state), "the second pick queues ChangeOperationKind");
    assert!(state.tree_menu.is_none() && state.retype_confirm.is_none());
    let before = state.pending.len();
    browser_menu::pick(state, &leaves, ix, &(usize::MAX - 4).to_string());
    assert_eq!(state.pending.len(), before, "a dark Paste queues nothing");
}

#[test]
fn a_tools_delete_needs_a_second_pick() {
    let mut h = shell_harness();
    let (leaves, ix) = row_of(&h.state().state, |l| matches!(l, Leaf::Tool(n) if n == "EM-0600-4FL"));
    let state = &mut h.state_mut().state;
    let delete = |s: &State| s.pending.iter().any(|c| matches!(c, CommandKind::DeleteTool(_)));
    let items = browser_menu::items(state, &leaves, ix);
    assert_eq!(labels(&items), ["Tool", "Delete"]);
    browser_menu::pick(state, &leaves, ix, "1");
    assert!(!delete(state), "the first pick arms Delete");
    assert!(labels(&browser_menu::items(state, &leaves, ix)).contains(&"Confirm delete".to_owned()));
    browser_menu::pick(state, &leaves, ix, "1");
    assert!(delete(state), "the second pick queues the undoable DeleteTool");
}

#[test]
fn the_model_and_fixtures_menus_keep_their_rows() {
    let mut h = shell_harness();
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: None, datum_from: None });
    h.run_steps(2);
    let state = &h.state().state;
    let (leaves, ix) = row_of(state, |l| matches!(l, Leaf::Model(n) if n == "Block"));
    let items = browser_menu::items(state, &leaves, ix);
    assert_eq!(labels(&items)[..3], ["Model", "Duplicate model", "Fixture"]);
    assert!(items[3].label.starts_with("Use as fixture"), "{:?}", labels(&items));
    assert!(items.iter().all(|i| !i.keep_open), "no model row arms a second pick");
    let (leaves, ix) = row_of(state, |l| matches!(l, Leaf::Page(_, crate::state::SetupPage::Fixtures)));
    let items = browser_menu::items(state, &leaves, ix);
    assert_eq!(labels(&items)[0], "Fixtures");
    assert!(items.iter().skip(1).all(|i| i.enabled), "outside the browser build every fixture row is live");
}

/// Shift+F10 on a focused row opens the kit menu; Enter on the fresh menu
/// answers its first live row: for a tool that is Delete, which only arms.
#[test]
fn enter_on_a_fresh_tool_menu_deletes_nothing() {
    let mut h = shell_harness();
    h.run_steps(2);
    h.get_by_label("Browser: EM-0600-4FL").focus();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
    h.run_steps(3);
    assert!(h.state().state.tree_menu.is_some(), "Shift+F10 opens the row's menu from the keyboard");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let state = &h.state().state;
    assert!(model::find_by_name(&state.world, "EM-0600-4FL").is_some(), "Enter did not delete the tool");
    assert!(!state.pending.iter().any(|c| matches!(c, CommandKind::DeleteTool(_))));
}

/// "Stop using as fixture" takes a workpiece out of the workholding and the
/// fixture collision check: it is the first live row of its menu, so it
/// needs a second pick like a tool's Delete.
#[test]
fn stop_using_as_fixture_needs_a_second_pick() {
    let mut h = shell_harness();
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: None, datum_from: None });
    h.state_mut().state.pending.push_back(CommandKind::TagFixture { name: "Block".into(), setup: None });
    h.run_steps(3);
    let (leaves, ix) = row_of(&h.state().state, |l| matches!(l, Leaf::Model(n) if n == "Block"));
    let state = &mut h.state_mut().state;
    let items = browser_menu::items(state, &leaves, ix);
    assert_eq!(labels(&items)[..2], ["Fixture", "Stop using as fixture"], "{:?}", labels(&items));
    let untag = |s: &State| s.pending.iter().any(|c| matches!(c, CommandKind::UntagFixture(_)));
    browser_menu::pick(state, &leaves, ix, "1");
    assert!(!untag(state), "the first pick arms it");
    assert!(labels(&browser_menu::items(state, &leaves, ix)).contains(&"Confirm stop using as fixture".to_owned()));
    browser_menu::pick(state, &leaves, ix, "1");
    assert!(untag(state), "the second pick queues the undoable UntagFixture");
}

/// An armed second pick lives only while its kit menu is open: Escape
/// closes the menu and clears the arm, so a later Enter cannot finish it.
#[test]
fn an_armed_delete_is_cleared_when_the_menu_closes() {
    let mut h = shell_harness();
    h.run_steps(2);
    h.get_by_label("Browser: EM-0600-4FL").click_secondary();
    h.run_steps(3);
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Delete").last().expect("the menu Delete").click();
    h.run_steps(3);
    assert!(h.state().state.retype_confirm.is_some(), "the first pick arms Delete and the menu stays");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.state().state.retype_confirm.is_none(), "closing the menu clears the arm");
    assert!(!h.state().state.pending.iter().any(|c| matches!(c, CommandKind::DeleteTool(_))));
}

/// The kit can open a menu on a press that is no click, which raises no
/// `Act::Menu`: a pick on a setup's Operations row activates that setup
/// itself, before it pastes or adds an entry.
#[test]
fn a_pick_on_a_setup_row_activates_that_setup() {
    let mut h = shell_harness();
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: Some("Second".into()), datum_from: None });
    h.state_mut().state.pending.push_back(CommandKind::CreateSetup { name: Some("Third".into()), datum_from: None });
    h.run_steps(3);
    let state = &mut h.state_mut().state;
    let active = camcraft_app::setup::active(&state.world).unwrap_or_default();
    let (leaves, ix) = row_of(state, |l| matches!(l, Leaf::SetupOps(s) if *s != active));
    let Leaf::SetupOps(setup) = leaves[ix].clone() else { panic!("an Operations row") };
    let items = browser_menu::items(state, &leaves, ix);
    let add = items.iter().find(|i| i.label == "Add pause (M0) after").expect("the add row").id.clone();
    state.pending.clear();
    browser_menu::pick(state, &leaves, ix, &add);
    let order: Vec<_> = state.pending.iter().collect();
    assert!(matches!(order.first(), Some(CommandKind::ActivateSetup(Some(s))) if *s == setup), "activate first: {}", order.len());
    assert!(matches!(order.get(1), Some(CommandKind::ProgramEntry(_))), "then the add");
}

/// The old menus' narrow-window pin: a kit menu opened near the right edge
/// of a 170-point window stays inside it.
#[test]
fn a_kit_menu_near_the_right_edge_stays_inside_the_window() {
    use solidcraft_ui_kit::browser::BrowserState;
    let rows = vec![tree_rows::Row {
        label: "Contour1".into(), suffix: String::new(), kind: tree_rows::Kind::Op, icon: None, state: None, selected: false, hidden: false, depth: 1,
    }];
    let leaves = vec![Leaf::Op("Contour1".into())];
    let menus = |_: usize| {
        ["Rename operation", "Delete operation (undoable)", "Add optional stop (M1) after"]
            .iter()
            .enumerate()
            .map(|(k, t)| solidcraft_ui_kit::menu::Item::action(&k.to_string(), t, ""))
            .collect::<Vec<_>>()
    };
    let screen = Vec2::new(170.0, 480.0);
    let mut h = Harness::builder().with_size(screen).build_ui_state(
        move |ui, state: &mut BrowserState| {
            let _ = crate::egui_app::browser_kit::show_with_menus(ui, state, &rows, &leaves, &HashMap::new(), None, &menus);
        },
        BrowserState::default(),
    );
    h.run_steps(3);
    h.get_by_label("Browser: Contour1").click_secondary();
    h.run_steps(4);
    for label in ["Rename operation", "Add optional stop (M1) after"] {
        let r = h.get_by_label(label).rect();
        assert!(r.right() <= screen.x + 0.5 && r.left() >= -0.5, "{label} stays inside the window: {r:?}");
    }
}
