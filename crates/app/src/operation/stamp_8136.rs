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
            .is_some_and(|t| match super::indexable_gate::waterline_tip_limit(&t) {
                // The #8140 blocker law: an indexable mill below 89 degrees
                // is refused over the cutting width at the tip, not over half
                // the swept diameter (which is the wider of the two).
                Some(limit) => *stepover > limit + 1e-9,
                None => *stepover > 0.5 * t.diameter,
            })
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
    use crate::tools::Tool;

    /// Whether the salt changes the stamp of `p` with the catalog `tool`.
    fn changes(tool: &str, p: &OpParams) -> bool {
        let t = crate::tools::catalog().into_iter().find(|(n, _)| *n == tool).map(|(_, t)| t).expect("catalog");
        changes_with(tool, &t, p)
    }

    /// Whether the salt changes the stamp of `p` with the tool `t` added
    /// under `name`.
    fn changes_with(name: &str, t: &Tool, p: &OpParams) -> bool {
        let world = crate::world::new_world();
        let mut h = History::default();
        h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(-5.0, -5.0, 0.0), Point3::new(5.0, 5.0, 10.0))));
        h.execute(&world, AddTool::new(&world, name, t.clone()).expect("tool"));
        let part = SrcRef::Entity("part".into());
        let stamp = |before: bool| {
            SKIP_WATERLINE_STEPOVER_SALT.with(|c| c.set(before));
            let s = current_stamp(&world, name, &part, p, "Op", None).expect("digest");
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

    #[test]
    fn a_face_mill_waterline_over_its_tip_width_reads_stale() {
        // The #8140 blocker law: the built-in 45-degree face mill (DC 50,
        // swept diameter 60, SEHT120408 insert corner radius 0.8) reads its
        // Waterline limit at the tip, (50 - 2 * 0.8) / 2 = 24.2 mm, where
        // half the swept diameter would still say 30 mm. A 27 mm stepover
        // is refused now and was not before. The facts mirror the derived
        // starter body of the indexable catalog (FaceMill45, four seats);
        // the catalog pane itself lists no face mill, so the tool is built
        // here over a catalog base, the pattern of the rotary-flow tests.
        let facts = camcraft_tools::milling_cutter::IndexableFacts {
            nominal_diameter: 50.0,
            max_diameter: 60.0,
            diameter_basis: camcraft_tools::milling_cutter::DiameterBasis::Max,
            lead_angle_deg: Some(45.0),
            apmx: 3.0,
            max_ramp_angle_deg: None,
            insert_grade: None,
            body_material: None,
            occupied_seats: 4,
            engaged_edges_per_insert: 1,
        };
        let base = crate::tools::catalog()
            .into_iter()
            .find(|(n, _)| *n == "EM-0600-4FL")
            .map(|(_, t)| t)
            .expect("catalog");
        let mill = Tool { indexable: Some(facts), diameter: 60.0, corner_r: 0.8, ..base };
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
        for kind in [OpType::Pocket3D, OpType::RotaryOffset, OpType::MultiAxisRough] {
            assert!(changes_with("FM-0500-SEHT", &mill, &rough(kind, PocketStrategy::Waterline, 27.0)), "{kind:?}: stale over the tip width");
            assert!(!changes_with("FM-0500-SEHT", &mill, &rough(kind, PocketStrategy::Waterline, 24.0)), "{kind:?} under the tip width: kept");
        }
    }
}
