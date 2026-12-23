//! #3893: the tool editor's footer Apply, out of `mod.rs` (#8275, the
//! 400-line law). One Apply queues the form (`ChangeTool`, or
//! `ReshapeTool` when a drawn cutter rides it) and, when the number
//! changed, `SetToolNumber` - the same commands as Properties' Apply.
//! #8275: then the command of each holder, body and stack draft that holds
//! unapplied edits (`State::unapplied_draft_steps`), so the footer lands
//! what the editor shows. A typed name lands last, and only if all earlier
//! steps succeed; the steps that land are one undo step.
//! Provenance: our own glue over the app commands; no HSMWorks material
//! involved.

use crate::state::{CommandKind, State};

pub(super) fn apply_tool(state: &mut State) {
    let rename = state.library_rename();
    let apply_fields = rename.is_none() || state.library_fields_changed();
    // Read while the editor holds its drafts: the swap below takes them.
    let drafts = state.unapplied_draft_steps();
    let apply = state.with_library_draft(|state, _| {
        let name = state.tool_ui.name.clone();
        let mut steps = Vec::new();
        if apply_fields {
            steps.push(state.apply_tool_numbers(&name));
            steps.extend(super::super::tool_settings::number_if_changed(state, &name));
        }
        steps.extend(drafts);
        if let Some((from, to)) = rename {
            steps.push(CommandKind::RenameTool { from, to });
        }
        CommandKind::ApplyLibraryTool { name, steps }
    });
    state.pending.extend(apply);
}
