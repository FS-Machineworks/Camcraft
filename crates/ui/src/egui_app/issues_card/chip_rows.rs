//! #8143: the chip-load phrase of an operation's Issues row. An operation
//! whose feed and posted speed pair is over the cutting-data table reads
//! Review (up to twice the limit) or Post refused (above it), and its row
//! names the factor, the material's table and the tool. The phrase comes from
//! the per-change hold cache: no judgement runs per frame (#2201).
//! Provenance: our own code over `camcraft_app::chip_pair`; no outside material.

use crate::state::State;
use flecs_ecs::prelude::Entity;

/// " Chip load x1.50 of the Mild steel table for T3." for a pair over the table, else empty.
/// Read after the operation's state, which fills the cache.
pub(crate) fn tail(state: &State, e: &Entity) -> String {
    state.checks_cache.holds.chip_phrase(e).map_or_else(String::new, |mut phrase| {
        phrase.get_mut(..1).map(str::make_ascii_uppercase);
        format!(" {phrase}.")
    })
}
