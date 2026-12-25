//! The id of the page in the Properties pane. The fields of a page keep their
//! state (typed text, a pending number, the first number shown, a refusal) in
//! egui's data under ids that come from where the field is drawn; two
//! operations of one kind draw the same fields in the same place. The page is
//! drawn inside an id of the thing it edits, by its entity (a rename keeps
//! the typed text; a new operation under an old name does not inherit it).
//! Provenance: our own page law over egui's documented ids; no vendor material.

use crate::state::{State, UiTarget};
use camcraft_app::model;

/// What the page edits, as an id: the entity of an operation, a tool or a
/// model, else the target itself, and always the document and the active
/// setup (two documents can have the same page open).
pub(in crate::egui_app) fn of(state: &State) -> String {
    let target = state.pane_target();
    let thing = match &target {
        UiTarget::Operation(n) | UiTarget::Tool(n) | UiTarget::Model(n) => {
            model::find_by_name(&state.world, n).map_or_else(|| format!("{target:?}"), |e| format!("{e:?}"))
        }
        other => format!("{other:?}"),
    };
    let kind = std::mem::discriminant(&target);
    format!("{kind:?}|{thing}|{:?}|{:?}", state.document_id(), camcraft_app::setup::active(&state.world))
}

/// A word for the page that a typed number was left on.
pub(in crate::egui_app) fn label(state: &State) -> String {
    match state.pane_target() {
        UiTarget::Operation(n) | UiTarget::Tool(n) | UiTarget::Model(n) => n,
        _ => "the page".to_owned(),
    }
}
