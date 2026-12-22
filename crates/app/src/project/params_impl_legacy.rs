//! The legacy readings of `ParamsDto`: the pre-picks start/exit fold
//! (moved out of `params_impl.rs` by the 400-line law; a pure move; the
//! drill settle lives in `params_impl_drill_settle.rs`, #7472).
//!
//! Provenance: our own file format; no vendor material consulted.

use super::super::*;

pub(super) fn legacy_picks(picks: &PathPicksDto, links: Option<&LinksDto>) -> crate::path_picks::PathPicks {
    let approach = links.and_then(|l| l.approach.as_ref());
    picks.with_legacy(approach.and_then(|a| a.start_point), approach.and_then(|a| a.exit_point))
}
