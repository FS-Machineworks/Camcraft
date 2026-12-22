//! #8143: the chip-load phrase of an operation's Issues row. An operation
//! whose feed and posted speed pair is over the cutting-data table reads
//! Review (up to twice the limit) or Post refused (above it), and its row
//! names the factor, the material's table and the tool.
//! Provenance: our own code over `camcraft_app::chip_pair`; no outside material.

use camcraft_app::chip_pair;
use flecs_ecs::prelude::{Entity, World};

/// " Chip load x1.50 of the Mild steel table for T3." for a pair over the table, else empty.
pub(crate) fn tail(w: &World, e: &Entity) -> String {
    chip_pair::of_entity(w, e).map_or_else(String::new, |f| {
        let mut phrase = f.phrase;
        phrase.get_mut(..1).map(str::make_ascii_uppercase);
        format!(" {phrase}.")
    })
}
