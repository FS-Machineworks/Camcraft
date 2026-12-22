//! Gate-parity helpers for [`crate::fixture_clearance`] (#7223): folds
//! turning/lathe and picked-tool steel laws from [`crate::fixture_struck::op_hits`]
//! so the clearance report never reports `Pass` on an operation that the
//! post gate refuses.
//!
//! Provenance: our own composition over `operation::picked_tool_steel_hits`
//! and `operation::lathe_steel_hits`; no vendor material consulted.

use camcraft_sim::fixture::FIXTURE_HIT_TOL;
use camcraft_tools::lathe_holder::LatheClearance;
use flecs_ecs::prelude::World;

use crate::cl::Toolpath as ClPath;
use crate::fixture::FixtureBox;
use crate::operation::{self, Section};
use crate::schema::Operation;
use crate::tools::Tool;
use crate::verify::clearance::{hole_for_move, FixtureClearance, PartClearance};
use crate::verify::{FixturePart, Warning};

/// True when an operation relies on turning/lathe steel laws whose exact
/// non-collision signed distance is not computed by the mill `steel_stack`.
pub(super) fn is_turning_op(op: &Operation, lathe: Option<&LatheClearance>) -> bool {
    op.params.kind().info().section == Section::Turning || lathe.is_some()
}

/// Run the non-mill workholding laws (`picked_tool_steel_hits` and
/// `lathe_steel_hits`) on a single fixture box, matching `fixture_struck::op_hits`.
pub(super) fn extra_fixture_hits(
    world: &World,
    op: &Operation,
    path: &ClPath,
    tool: &Tool,
    lathe: Option<&LatheClearance>,
    fbox: &FixtureBox,
    is_fixed: bool,
) -> Result<Vec<Warning>, String> {
    let one = std::slice::from_ref(fbox);
    let steel = if is_fixed { (&[][..], one) } else { (one, &[][..]) };
    let mut hits = operation::picked_tool_steel_hits(world, op, path, tool, steel)?;
    if let Some(body) = lathe {
        for w in operation::lathe_steel_hits(world, op, path, body, steel)
            .map_err(|e| format!("tool {}: {e}", op.tool))?
        {
            if !hits.contains(&w) {
                hits.push(w);
            }
        }
    }
    Ok(hits)
}

fn fold_part_slot(slot: &mut Option<PartClearance>, cand: PartClearance) {
    if slot.is_none_or(|cur| cur.distance_mm >= 0.0) {
        *slot = Some(cand);
    }
}

/// Fold any `FixtureHit` warnings from turning/lathe or picked-tool laws into
/// `cl` as a strictly negative clearance (`-FIXTURE_HIT_TOL`), creating a
/// `FixtureClearance` if the mill stack produced `None`.
pub(super) fn fold_extra_hits(
    mut cl: Option<FixtureClearance>,
    path: &ClPath,
    hits: &[Warning],
    used_mesh: bool,
) -> Option<FixtureClearance> {
    for hit in hits {
        let Warning::FixtureHit { at, fixture_part } = *hit else {
            continue;
        };
        let hole = hole_for_move(path, at);
        let position = path.moves.get(at).map_or([0.0; 3], |m| [m.to.x, m.to.y, m.to.z]);
        let cand = PartClearance { distance_mm: -FIXTURE_HIT_TOL, move_index: at, hole, position };
        let entry = cl.get_or_insert_with(|| FixtureClearance {
            min_distance_mm: cand.distance_mm,
            min_part: fixture_part,
            move_index: at,
            hole,
            position,
            cutter: None,
            shank: None,
            holder: None,
            spindle: None,
            holes: Vec::new(),
            used_mesh,
            unjudged_moves: 0,
        });
        if entry.min_distance_mm >= 0.0 {
            entry.min_distance_mm = cand.distance_mm;
            entry.min_part = fixture_part;
            entry.move_index = at;
            entry.hole = hole;
            entry.position = position;
        }
        match fixture_part {
            FixturePart::Flute | FixturePart::Rapid => fold_part_slot(&mut entry.cutter, cand),
            FixturePart::Shank => fold_part_slot(&mut entry.shank, cand),
            FixturePart::Holder => fold_part_slot(&mut entry.holder, cand),
            FixturePart::Spindle => fold_part_slot(&mut entry.spindle, cand),
        }
    }
    cl
}
