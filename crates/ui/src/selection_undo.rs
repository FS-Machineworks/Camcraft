//! One-step undo of a whole-model click in an open operation (#6934).
//! Provenance: our own undo-law routing over `SelectEntity`; no outside
//! source. Selection is view state, not on the undo timeline (#6894), so a
//! Models click makes no step. Without
//! this memory, the next Undo would delete the operation that the user
//! just created. The memory is view state: never saved, never a step.
//! #6929: when a step came after the click, Undo takes that step first and
//! the memory is retired; an Undo that then removes its operation takes the
//! click's selection with it, so the model does not stay lit.

use camcraft_app::model;

use crate::state::State;

/// The selection before a Models click, the selection that the click set,
/// the open operation and the newest history step then.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionUndo {
    prev: Option<String>,
    set: Option<String>,
    op: String,
    top: Option<u64>,
    /// `false` once a step came after the click (#6929): it no longer undoes
    /// the click, it only waits for an Undo that removes `op`.
    live: bool,
}

impl State {
    /// A Models click in an open operation is about to change the selection
    /// to `next`: remember the old one. A click that changes nothing keeps
    /// the memory as it is.
    pub(crate) fn remember_selection_for_undo(&mut self, next: Option<&str>) {
        if self.op_ui.name.is_empty() {
            return;
        }
        let prev = self.selection.first_name(&self.world);
        if prev.as_deref() != next {
            self.selection_undo = Some(SelectionUndo {
                prev,
                set: next.map(str::to_owned),
                op: self.op_ui.name.clone(),
                top: self.history.top_id(),
                live: true,
            });
        }
    }

    /// Undo the last Models click, when no history step came after it, the
    /// same operation is open and the selection is still the click's. `true`
    /// when it did; the history is not touched then. Else the memory drops.
    pub(crate) fn undo_selection_click(&mut self) -> bool {
        let Some(mem) = self.selection_undo.take() else {
            return false;
        };
        let now = self.selection.first_name(&self.world);
        if self.op_ui.name != mem.op || now != mem.set {
            return false;
        }
        if !mem.live || mem.top != self.history.top_id() {
            self.selection_undo = Some(SelectionUndo { live: false, ..mem });
            return false;
        }
        self.select(mem.prev.as_deref());
        self.clear_pick_highlight();
        *self.status = String::from("undo selection");
        true
    }

    /// The operation of the click memory is in the document (#6929).
    pub(crate) fn click_op_exists(&self) -> bool {
        self.selection_undo.as_ref().is_some_and(|m| model::find_by_name(&self.world, &m.op).is_some())
    }

    /// After an Undo (#6929): when it removed the operation of the click
    /// memory (`had_op` before, gone now), the selection that the click set
    /// goes back to the one before it, if it is still the click's.
    pub(crate) fn drop_click_of_removed_op(&mut self, had_op: bool) {
        if !had_op || self.click_op_exists() {
            return;
        }
        let Some(mem) = self.selection_undo.take() else {
            return;
        };
        if self.selection.first_name(&self.world) == mem.set {
            self.select(mem.prev.as_deref());
        }
    }
}
