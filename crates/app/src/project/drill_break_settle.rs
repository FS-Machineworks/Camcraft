//! The drill break-through settle on load (#2441), moved verbatim out of
//! `params_impl.rs` (the 400-line law).
//!
//! Provenance: our own file format; no vendor material consulted.

use super::*;

/// Pre-v68 projects omitted `break_through_from` and posted to the drill tip;
/// settle absent keys to `Tip` on load so saved operations and cached paths
/// do not shift (#2441).
pub(in crate::project) fn settle_drill_break_through(entities: &mut [EntityDto]) {
    for row in entities {
        if let Some(op) = &mut row.operation
            && let ParamsDto::Drill { break_through_from, .. } = &mut op.params
            && break_through_from.is_none()
        {
            *break_through_from = Some(BreakThroughFromDto::Tip);
        }
    }
}
