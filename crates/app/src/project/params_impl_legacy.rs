//! The legacy readings of `ParamsDto`: the pre-picks start/exit fold
//! and the pre-v68 drill break-through settle (moved out of
//! `params_impl.rs` by the 400-line law; a pure move).
//!
//! Provenance: our own file format; no vendor material consulted.

use super::super::*;

pub(super) fn legacy_picks(picks: &PathPicksDto, links: Option<&LinksDto>) -> crate::path_picks::PathPicks {
    let approach = links.and_then(|l| l.approach.as_ref());
    picks.with_legacy(approach.and_then(|a| a.start_point), approach.and_then(|a| a.exit_point))
}

/// Pre-v68 projects omitted `break_through_from` and posted to the drill tip;
/// settle absent keys to `Tip` on load so saved operations and cached paths
/// do not shift (#2441).
pub(crate) fn settle_drill_break_through(entities: &mut [EntityDto]) {
    for row in entities {
        if let Some(op) = &mut row.operation
            && let ParamsDto::Drill { break_through_from, .. } = &mut op.params
            && break_through_from.is_none()
        {
            *break_through_from = Some(BreakThroughFromDto::Tip);
        }
    }
}
