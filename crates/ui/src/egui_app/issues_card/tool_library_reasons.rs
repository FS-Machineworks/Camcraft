//! The Issues rows of the tool library window (#6300, UI audit #6292 group
//! C): the reasons that its pages no longer print. A page shows a state
//! word (`REFUSED`, `WARNING`, `UNAPPLIED`); the reason is a row here.
//! The rows come from what the open window holds: the Tool-scope refusal
//! of the last command, and the reasons that the drawn pages posted this
//! frame (`ToolLibraryView::reasons`, cleared with each frame and with the
//! window), so nothing grows and nothing outlives the window.
//! Provenance: our own code; no HSMWorks material involved.

use super::rows::{Fix, IssueRow, Level};
use crate::state::{ErrorScope, State};

/// The state word of a page that has a refusal in the Issues card.
pub(crate) const REFUSED: &str = "Refused - see Issues";
/// The state word of a page that has a warning in the Issues card.
pub(crate) const WARNING: &str = "Warning - see Issues";
/// The state word of a draft that is not applied.
pub(crate) const UNAPPLIED: &str = "Unapplied changes";

fn row(failed: bool, site: &str, text: &str) -> IssueRow {
    IssueRow {
        level: if failed { Level::Failed } else { Level::Review },
        cause: format!("Tool library: {text}"),
        fix: Fix::ToolLibrary(site.to_owned()),
    }
}

/// The rows of the open tool library window; none when it is closed.
pub(crate) fn rows(state: &State) -> Vec<IssueRow> {
    let Some(view) = state.tool_library.as_ref() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(msg) = state.error_for(ErrorScope::Tool) {
        out.push(row(true, "refusal", msg));
    }
    out.extend(view.reasons.iter().map(|r| row(r.failed, r.site, &r.text)));
    out
}

/// Draw a state word of the window: red for a refusal, the warning ink for
/// a warning. The reason itself is the Issues row.
pub(crate) fn word(ui: &mut egui::Ui, state: &State, failed: bool, text: &str) {
    let inks = super::super::colorvision::text_inks(ui, &state.world);
    let ink = if failed { inks.error } else { super::super::theme::current().warn_ink };
    ui.colored_label(ink, text);
}

/// The Tool-scope refusal of the last command as a state word, where a
/// page printed it before; nothing when there is none.
pub(crate) fn refusal_word(ui: &mut egui::Ui, state: &State) {
    if state.error_for(ErrorScope::Tool).is_some() {
        word(ui, state, true, REFUSED);
    }
}
