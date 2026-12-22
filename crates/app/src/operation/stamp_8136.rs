//! The scoped salt of #8136: a 3D Pocket, Rotary Offset or
//! Multi-Axis Rough under Waterline refuses by name now a stepover over
//! half its tool diameter, where posts of the full depth could stay
//! between the rings. A cache made before with such a stepover reads Stale
//! once. Every other strategy, stepover and kind keeps its stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the
//! #7117 / #7442 pattern); no vendor material.

use std::hash::Hasher;

use flecs_ecs::prelude::World;

use super::OpParams;
use crate::machining2d::PocketStrategy;
use crate::model;

/// Whether this op is refused now and was not before.
fn applies(world: &World, tool_name: &str, params: &OpParams) -> bool {
    let (OpParams::Pocket3D { strategy, stepover, .. }
    | OpParams::RotaryOffset { strategy, stepover, .. }
    | OpParams::MultiAxisRough { strategy, stepover, .. }) = params
    else {
        return false;
    };
    *strategy == PocketStrategy::Waterline
        && model::find_by_name(world, tool_name)
            .and_then(|e| model::tool_of(world, &e))
            .is_some_and(|t| *stepover > 0.5 * t.diameter)
}

/// Write the #8136 salt into `h` where [`applies`] holds.
pub(super) fn write(world: &World, tool_name: &str, params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if !skip_salt() && applies(world, tool_name, params) {
        h.write(b"waterline-stepover-reach-8136");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved before the salt did.
    static SKIP_WATERLINE_STEPOVER_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_WATERLINE_STEPOVER_SALT.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip_salt() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, History, ImportModel};
    use crate::geometry::{Point3, cube};
    use crate::operation::{OpType, SrcRef, current_stamp, seed_params};

    /// Whether the salt changes the stamp of `p` with the catalog `tool`.
    fn changes(tool: &str, p: &OpParams) -> bool {
        let world = crate::world::new_world();
        let mut h = History::default();
        h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(-5.0, -5.0, 0.0), Point3::new(5.0, 5.0, 10.0))));
        let t = crate::tools::catalog().into_iter().find(|(n, _)| *n == tool).map(|(_, t)| t).expect("catalog");
        h.execute(&world, AddTool::new(&world, tool, t).expect("tool"));
        let part = SrcRef::Entity("part".into());
        let stamp = |before: bool| {
            SKIP_WATERLINE_STEPOVER_SALT.with(|c| c.set(before));
            let s = current_stamp(&world, tool, &part, p, "Op", None).expect("digest");
            SKIP_WATERLINE_STEPOVER_SALT.with(|c| c.set(false));
            s
        };
        stamp(true) != stamp(false)
    }

    #[test]
    fn a_wide_waterline_cache_saved_before_8136_reads_stale_and_no_other() {
        let rough = |kind: OpType, how: PocketStrategy, step: f64| {
            let mut p = seed_params(kind.ordinal());
            if let OpParams::Pocket3D { strategy, stepover, .. }
            | OpParams::RotaryOffset { strategy, stepover, .. }
            | OpParams::MultiAxisRough { strategy, stepover, .. } = &mut p
            {
                (*strategy, *stepover) = (how, step);
            }
            p
        };
        for (kind, tool) in [(OpType::Pocket3D, "EM-0600-4FL"), (OpType::RotaryOffset, "BN-0600"), (OpType::MultiAxisRough, "BN-0600")] {
            assert!(changes(tool, &rough(kind, PocketStrategy::Waterline, 4.0)), "{kind:?}: stale");
            assert!(!changes(tool, &rough(kind, PocketStrategy::Waterline, 3.0)), "{kind:?} at the limit: kept");
            assert!(!changes(tool, &rough(kind, PocketStrategy::Zigzag, 4.0)), "{kind:?} rows: kept");
        }
    }
}
