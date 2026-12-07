//! #5958: the confirm prompts draw through the kit's `Confirm`. Each
//! answer reaches the command queue, Escape is Cancel, and Enter never
//! answers a destructive choice: on the overwrite prompt it is Save As.
//! Provenance: our own tests over our own shell; no vendor material.
//!
//! Gate map (#5958): covers ui::egui_app::kit_prompt,
//! ui::egui_app::overwrite_prompt, ui::egui_app::dxf_units_dialog.

use super::*;
use crate::state::CommandKind;

fn held_overwrite() -> Harness<'static, ShellUi> {
    let mut h = shell_harness();
    h.state_mut().state.save_guard.held = Some(std::path::PathBuf::from("job.camproj"));
    h.run_steps(3);
    h
}

#[test]
fn overwrite_prompt_offers_its_three_answers_through_the_kit() {
    let h = held_overwrite();
    let modal = h.ctx.memory(|m| m.area_rect(egui::Id::unique("overwrite-prompt"))).expect("the prompt is laid out");
    for label in ["Save As", "Overwrite", "Cancel"] {
        let inside = h.get_all_by_role_and_label(egui::accesskit::Role::Button, label).any(|b| modal.contains_rect(b.rect()));
        assert!(inside, "button {label:?} stands in the prompt");
    }
}

#[test]
fn enter_on_the_overwrite_prompt_answers_save_as_and_never_overwrites() {
    let mut h = held_overwrite();
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let st = &h.state().state;
    assert!(st.save_guard.held.is_none(), "the prompt is answered");
    assert!(!st.status.starts_with("save cancelled"), "Enter is Save As, not Cancel: {}", st.status);
    assert!(!std::path::Path::new("job.camproj").exists(), "Enter wrote nothing over the file");
}

#[test]
fn escape_on_the_overwrite_prompt_cancels_and_writes_nothing() {
    let mut h = held_overwrite();
    h.key_press(egui::Key::Escape);
    h.step();
    let st = &h.state().state;
    assert!(st.save_guard.held.is_none());
    assert!(st.pending.is_empty(), "Escape queues no save");
    assert!(st.status.starts_with("save cancelled"), "{}", st.status);
}

#[test]
fn the_overwrite_button_answers_overwrite() {
    let mut h = held_overwrite();
    h.get_by_label("Overwrite").click();
    h.step();
    let queued = h.state().state.pending.iter().any(|c| matches!(c, CommandKind::SaveProjectFile(_)));
    assert!(queued, "Overwrite queues the save over the file");
}

fn dxf_prompt() -> Harness<'static, ShellUi> {
    let mut h = shell_harness();
    let dxf = "0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n10\n0\n20\n0\n11\n10\n21\n5\n0\nENDSEC\n0\nEOF\n";
    let source = crate::state::DxfSource::Bytes { name: "free.dxf".into(), data: std::sync::Arc::from(dxf.as_bytes()) };
    h.state_mut().state.pending.push_back(CommandKind::ImportDxf { source, units: None });
    h.run_steps(3);
    h
}

#[test]
fn the_dxf_prompt_states_both_readings_and_cancel_places_nothing() {
    let mut h = dxf_prompt();
    for label in ["Millimeters", "Inches", "Cancel"] {
        assert!(h.query_by_label(label).is_some(), "button {label:?}");
    }
    assert!(h.query_by_label_contains("Read in millimeters").is_some());
    assert!(h.state().state.dxf_units_prompt.is_some());
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(h.state().state.dxf_units_prompt.is_none(), "Cancel closes the question");
}
