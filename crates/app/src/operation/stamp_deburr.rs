//! The scoped salts of Multi-Axis Deburr: each change to what that
//! generator emits (#5636 joined inner corners, #5943 joined convex
//! corners) makes a cache saved before it read Stale once, and no other
//! operation's stamp moves. A scoped salt is used and not a
//! `GENERATOR_OUTPUT_VERSION` bump, because the bump would make the cache
//! of every operation kind Stale for a change to one kind. The next deburr
//! salt is one more entry in [`SALTS`].
//! Provenance: our own staleness design (`stamp`, the #3704 law); no
//! vendor material.

use std::hash::Hasher;

use super::OpParams;

/// One entry per generator change, oldest first. The digest writes the
/// first [`VERSION`] entries; never edit or reorder an entry, only append.
const SALTS: &[&[u8]] = &[b"multiaxis-deburr-loop-5636", b"multiaxis-deburr-convex-5943"];

/// The Multi-Axis Deburr output version: the count of salts in force.
pub(super) const VERSION: usize = SALTS.len();

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved at an older deburr version.
    static VERSION_OVERRIDE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn version() -> usize {
    VERSION_OVERRIDE.with(std::cell::Cell::get).unwrap_or(VERSION).min(VERSION)
}

#[cfg(not(test))]
const fn version() -> usize {
    VERSION
}

/// The salts in force, for a Multi-Axis Deburr op only.
pub(super) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if matches!(params, OpParams::MultiAxisDeburr { .. }) {
        for salt in SALTS.iter().take(version()) {
            h.write(salt);
        }
    }
}

/// Test seam: run `f` with the digest of a document saved at deburr
/// version `v` (0 = before #5636, 1 = before #5943).
#[cfg(test)]
pub(super) fn at_version<T>(v: usize, f: impl FnOnce() -> T) -> T {
    VERSION_OVERRIDE.with(|c| c.set(Some(v)));
    let out = f();
    VERSION_OVERRIDE.with(|c| c.set(None));
    out
}

#[cfg(test)]
#[path = "stamp_5636_tests.rs"]
mod deburr_loop_5636_tests;

#[cfg(test)]
#[path = "stamp_5943_tests.rs"]
mod deburr_convex_5943_tests;
