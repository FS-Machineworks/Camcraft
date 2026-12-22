//! The scoped salt of #8137: a Trochoidal Slot whose forward step
//! leaves high cusps on the walls is refused by name now, where it was
//! posted without a word. The limit is at least one tool radius on a
//! straight wall and less on the outer wall of a curve, so a cache made
//! before with a step over half the tool radius reads Stale once. A
//! shorter step, and every other kind, keeps its stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the
//! #7117 / #7442 pattern); no vendor material.

use std::hash::Hasher;

use flecs_ecs::prelude::World;

use super::OpParams;
use crate::model;

/// Whether this op's outcome can have changed.
fn applies(world: &World, tool_name: &str, params: &OpParams) -> bool {
    let OpParams::TrochoidalSlot { step, .. } = params else { return false };
    model::find_by_name(world, tool_name)
        .and_then(|e| model::tool_of(world, &e))
        .is_some_and(|t| *step > 0.25 * t.diameter)
}

/// Write the #8137 salt into `h` where [`applies`] holds.
pub(super) fn write(world: &World, tool_name: &str, params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if !skip_salt() && applies(world, tool_name, params) {
        h.write(b"trochoid-step-reach-8137");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved before the salt did.
    static SKIP_TROCHOID_STEP_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_TROCHOID_STEP_SALT.with(std::cell::Cell::get)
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
            SKIP_TROCHOID_STEP_SALT.with(|c| c.set(before));
            let s = current_stamp(&world, tool, &part, p, "Op", None).expect("digest");
            SKIP_TROCHOID_STEP_SALT.with(|c| c.set(false));
            s
        };
        stamp(true) != stamp(false)
    }

    #[test]
    fn a_long_step_cache_saved_before_8137_reads_stale_and_no_other() {
        let slot = |s: f64| {
            let mut p = seed_params(OpType::TrochoidalSlot.ordinal());
            if let OpParams::TrochoidalSlot { step, .. } = &mut p {
                *step = s;
            }
            p
        };
        assert!(changes("EM-1000-4FL", &slot(10.0)), "a long step: stale");
        assert!(!changes("EM-1000-4FL", &slot(1.0)), "the default step: kept");
        assert!(!changes("EM-1000-4FL", &seed_params(OpType::Slot.ordinal())), "another kind: kept");
    }
}
