//! The machine-mode prompt (#5489): a modal over the shell while a mode
//! switch waits on `state.mode_prompt`. It asks before the document's
//! machine is replaced and names the operations and the post that the new
//! machine does not take. Switch and Cancel answer through the command
//! queue (`CommandKind::ResolveMachineMode`); Escape or a click on the
//! backdrop is Cancel.
//!
//! Provenance: our own layout over egui's `Modal`, after the unsaved
//! prompt (#107). No HSMWorks material.

use egui::Id;

use crate::state::{CommandKind, State};

pub(crate) fn window(ctx: &egui::Context, state: &mut State) {
    let Some(held) = state.mode_prompt.as_ref() else {
        return;
    };
    let question = held.question();
    let findings = held.findings();
    let mut answer = None;
    let response = super::window_chrome::modal(ctx, Id::unique("machine-mode-prompt")).show(ctx, |ui| {
        ui.set_max_width(380.0);
        ui.heading("Switch machine mode");
        ui.label(question);
        for line in &findings {
            ui.label(line);
        }
        if !findings.is_empty() {
            ui.label("The post refuses what does not fit. Undo restores the old machine.");
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if super::layout::kit_primary(ui, true, "Switch").clicked() {
                answer = Some(true);
            }
            if ui.button("Cancel").clicked() {
                answer = Some(false);
            }
        });
    });
    if answer.is_none() && response.should_close() {
        answer = Some(false);
    }
    if let Some(switch) = answer {
        state.pending.push_back(CommandKind::ResolveMachineMode(switch));
    }
}
