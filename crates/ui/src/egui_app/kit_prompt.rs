//! The one way a small confirm prompt is drawn (#5958): SolidCraft's kit
//! `Confirm` (its modal window frame, title row, close button and footer)
//! with only CamCraft's message inside. The prompts (`unsaved_prompt`,
//! `overwrite_prompt`, `step_units_prompt`, `dxf_units_dialog`) answer through
//! the command queue; this helper only turns the kit's answer into one value.
//! Escape and the close button are Cancel; Enter answers `Ok`, the primary.
//!
//! Provenance: our own glue over the kit's public `Confirm`; no vendor material.

use egui::{Id, Ui};
use solidcraft_ui_kit::{Action, Confirm, Tone};

/// The three answers of a prompt: the primary (Enter, rightmost), the
/// secondary left action and Cancel.
pub(crate) struct Labels<'a> {
    pub ok: &'a str,
    pub left: &'a str,
    pub cancel: &'a str,
}

/// Draw a modal prompt. Returns the answer of this frame: `Ok`, `Apply`
/// (the left action) or `Cancel` (Cancel, Escape or the close button), or
/// `None` while the prompt waits.
pub(crate) fn ask(
    ctx: &egui::Context,
    id: Id,
    (icon, title, tone): (&str, &str, Tone),
    labels: &Labels<'_>,
    message: impl FnOnce(&mut Ui),
) -> Option<Action> {
    super::icons::ensure_kit_icons();
    let (closed, action) = Confirm::new(id, icon, title)
        .tone(tone)
        .actions(labels.ok, labels.cancel, Some(labels.left))
        .secondary_left()
        .show(ctx, true, message);
    match action {
        Action::None if closed => Some(Action::Cancel),
        Action::None => None,
        other => Some(other),
    }
}

/// One wrapped line of a prompt's message: the kit window has a fixed
/// width, so a long sentence wraps and is never cut off.
pub(crate) fn message(ui: &mut Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(text.into()).wrap());
}
