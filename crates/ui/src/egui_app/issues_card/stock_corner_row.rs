//! #8438: a stored work zero that sits off the material an earlier setup left.
//! Provenance: our own Issues row. No vendor material.

use camcraft_app::setup;

use super::rows::{Fix, IssueRow, Level};
use crate::state::State;

pub(crate) fn collect(state: &State, out: &mut Vec<IssueRow>) {
    for name in setup::names(&state.world) {
        let found = crate::stock_corner_cache::read(state, Some(&name));
        let Some(cause) = camcraft_app::stock_corner::off_line(&state.world, &name, &found) else {
            continue;
        };
        out.push(IssueRow {
            level: Level::Review,
            cause,
            fix: Fix::ChooseOffset(name),
            op: None,
        });
    }
}
