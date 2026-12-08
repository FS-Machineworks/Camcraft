//! #5960: the read-only lists on the SolidCraft kit rows (`kit_rows`):
//! the Post dialog's Operations tab, the tool library's holder rows (by
//! taper, folding) and its component rows. A pick is view state or
//! opens a view; none lands or queues a command.
//! Gate map: covers ui::egui_app::kit_rows, ui::egui_app::post_dialog_tabs,
//! ui::egui_app::tool_library_dialog.
//! Provenance: our own structural tests; no HSMWorks material involved.

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::tool_library_components::{lib_dir, open_library, shell};
use super::tool_library_editor::{H, library_window};
use super::tool_library_holders_ui::{filter_to_holder, open_holders};
use super::tool_library_mockup::HOLDER;
use super::*;
use crate::egui_app::post_dialog::PostDialogTab;
use crate::egui_app::post_dialog_tabs::OPS_HEADS;

fn enter(h: &mut H) {
    h.event(egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    h.run_steps(3);
}

fn calm(h: &H) -> (usize, bool) {
    let st = &h.state().state;
    (st.history.done_len(), st.pending.is_empty())
}

/// The Operations tab lists each operation as a kit row named by the
/// operation, under its heads.
#[test]
fn the_post_operations_tab_lists_each_operation_as_a_kit_row() {
    let mut h = shell_harness();
    h.run_steps(2);
    h.state_mut().state.pending.push_back(CommandKind::PostProgramDialog);
    h.run_steps(2);
    match h.state_mut().state.post_dialog.as_mut() {
        Some(d) => d.tab = PostDialogTab::Operations,
        None => panic!("the Post dialog is open"),
    }
    h.run_steps(3);
    for head in OPS_HEADS {
        assert!(h.query_all_by_label(head).next().is_some(), "the head {head:?} shows");
    }
    assert!(h.query_by_role_and_label(Role::Button, "Contour1").is_some(), "the seeded operation is a kit row");
}

/// A taper's heading folds its holders and opens them again; the fold is
/// view state.
#[test]
fn a_taper_heading_folds_its_holders() {
    let mut h = shell_harness();
    h.run_steps(2);
    open_holders(&mut h);
    let before = calm(&h);
    let has = |h: &H, label: &str| library_window(h).query_all_by_label(label).next().is_some();
    assert!(has(&h, "CAT40 ER32"), "the CAT40 holders show");
    fold(&mut h, "CAT40");
    assert!(!has(&h, "CAT40 ER32"), "the folded taper hides its holders");
    assert!(has(&h, "BT30 ER20"), "another taper keeps its holders");
    fold(&mut h, "CAT40");
    assert!(has(&h, "CAT40 ER32"), "the taper opens again");
    assert_eq!(calm(&h), before, "a fold lands no command and queues none");
}

/// Enter on the focused holder row opens the holder view, as a click does.
#[test]
fn enter_on_a_focused_holder_row_opens_it() {
    let mut h = shell_harness();
    h.run_steps(2);
    open_holders(&mut h);
    filter_to_holder(&mut h);
    let before = calm(&h);
    library_window(&h).get_by_role_and_label(Role::Button, HOLDER).focus();
    h.run_steps(2);
    enter(&mut h);
    let open = h.state().state.tool_library.as_ref().and_then(|v| v.holders.open.clone());
    assert_eq!(open.as_deref(), Some(HOLDER), "the holder view is open");
    assert_eq!(calm(&h), before, "opening a holder lands no command");
}

/// Focus a taper heading (it may be below the fold of the list) and
/// press Enter on it.
fn fold(h: &mut H, taper: &str) {
    library_window(h).get_by_role_and_label(Role::DisclosureTriangle, taper).focus();
    h.run_steps(2);
    enter(h);
}

/// The kit row whose name starts with `name`: the widest such button (a
/// name cell is clickable too). Its name is "name (id)" when two library
/// parts share the name.
fn row_named<'a>(h: &'a H, name: &'a str) -> egui_kittest::Node<'a> {
    library_window(h)
        .query_all_by(move |n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(name)))
        .max_by(|a, b| a.rect().width().total_cmp(&b.rect().width()))
        .unwrap_or_else(|| panic!("a kit row is named {name:?}"))
}

/// Enter on a focused library component row picks it (the buttons then
/// act on it); the pick is view state.
#[test]
fn enter_on_a_focused_component_row_picks_it() {
    let dir = lib_dir("kit-rows");
    let mut h = shell(&dir);
    open_library(&mut h);
    let before = calm(&h);
    row_named(&h, "BT40 ER32").focus();
    h.run_steps(2);
    enter(&mut h);
    let picked = h.state().state.tool_library.as_ref().and_then(|v| v.components.selected.clone());
    assert_eq!(picked.as_deref(), Some("builtin:holder:BT40 ER32"), "the row is picked");
    assert_eq!(row_named(&h, "BT40 ER32").accesskit_node().is_selected(), Some(true), "the picked row is the kit's selected row");
    assert_eq!(calm(&h), before, "a pick lands no command");
    let _ = std::fs::remove_dir_all(&dir);
}
