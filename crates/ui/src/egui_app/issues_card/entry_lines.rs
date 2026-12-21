//! The entry lines of an operation's Review row (#8033): after the lead, the
//! entry status lines the operation page's banner shows, whether or not
//! the operation also carries a verify warning, so the Issues row names the
//! same level (a dive down a wall) in both cases.
//! Provenance: our own code; no HSMWorks material involved.

use camcraft_app::model;
use flecs_ecs::prelude::Entity;

use super::rows::IssueRow;

/// `row` with the entry status lines of the operation under its cause.
pub(super) fn with_lines(state: &crate::state::State, e: &Entity, mut row: IssueRow) -> IssueRow {
    let lines = model::with_toolpath(&state.world, e, |tp| crate::egui_app::approach_page::entry_status_lines(&tp.path.notes)).unwrap_or_default();
    for line in lines {
        row.cause.push('\n');
        row.cause.push_str(&line);
    }
    row
}
