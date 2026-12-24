//! The post-gate reading of one carried fixture (#321, #8503).
//!
//! Provenance: the same as the parent module (our own design; plain
//! re-clamp practice from machine-tool handbooks). No vendor material
//! consulted.

use flecs_ecs::prelude::{Entity, World};

use super::{
    FIXTURE_HOLD_NOT_JUDGED, FIXTURE_IN_CARRIED, MESH_VISIT_BUDGET, box_columns,
    mesh_penetration_within, penetration_within,
};
use crate::fixture::FixtureBox;
use crate::geometry::Point3;
use crate::model;
use crate::stock_sim::{Body, SCAN_WORK_BUDGET, ScanWork};
use camcraft_sim::fixture_mesh::FixtureMesh;

/// Box clear, a proven depth (mm), or an unread wall on a stock with no
/// continuous history (#8503). That last one is not a depth.
enum HoldRead {
    Clear,
    Depth(f64),
    OpenStock,
}

/// A box that holds no column centre, within one cell of material, on
/// stock with no continuous history (#8503). The wall between that
/// centre and the box is not judged. A recorded history stays clear
/// here: the boundary scan reads a wall the columns miss.
fn open_neighbour(body: &Body, b: &FixtureBox) -> bool {
    if body.has_continuous_history() {
        return false;
    }
    let c = body.dex.cell;
    let wide = FixtureBox {
        min: Point3::new(b.min.x - c, b.min.y - c, b.min.z),
        max: Point3::new(b.max.x + c, b.max.y + c, b.max.z),
    };
    box_columns(body, &wide).is_some()
}

/// One fixture's depth in `body`: the box flags, the mesh judges what it
/// flagged (#1530). A coarse-fidelity fixture (#864) or a mesh that
/// refuses keeps the box verdict, logged. On open stock, a box with no
/// column of its own still names the gap when material sits within one
/// cell (#8503).
fn fixture_depth(
    world: &World,
    fname: &str,
    fe: &Entity,
    body: &Body,
    work: &mut ScanWork,
) -> HoldRead {
    let Some(a) = model::entity_world_aabb(world, fe) else {
        return HoldRead::Clear;
    };
    let b = FixtureBox {
        min: a.min,
        max: a.max,
    };
    let Some(boxed) = penetration_within(body, &b, work) else {
        return if open_neighbour(body, &b) {
            HoldRead::OpenStock
        } else {
            HoldRead::Clear
        };
    };
    if crate::model_fidelity::chord_of(world, fe).is_some() {
        return HoldRead::Depth(boxed);
    }
    let Some(tris) = model::world_facets(world, fe) else {
        return HoldRead::Depth(boxed);
    };
    match FixtureMesh::build(&tris) {
        Ok(mesh) => {
            let mut budget = MESH_VISIT_BUDGET;
            let d = mesh_penetration_within(body, &b, &mesh, &mut budget, work);
            if budget == 0 {
                tracing::info!(fixture = %fname, "carried-stock hold partly judged by the bounding box: the mesh visit budget ran out");
            }
            match d {
                Some(d) => HoldRead::Depth(d),
                None if !body.has_continuous_history() => HoldRead::OpenStock,
                None => HoldRead::Clear,
            }
        }
        Err(why) => {
            tracing::info!(fixture = %fname, "carried-stock hold judged by the bounding box: {why}");
            HoldRead::Depth(boxed)
        }
    }
}

/// The gate's carried-workholding clause: per setup entered with a
/// carried body, one problem per tagged fixture standing in it. The
/// setup's first op in program order reads the chain (every op of a
/// setup is entered with the same body).
#[must_use]
pub fn carried_fixture_problems(world: &World) -> Vec<String> {
    carried_fixture_problems_with(world, ScanWork::new(SCAN_WORK_BUDGET))
}

/// [`carried_fixture_problems`] paid from `work`: one budget for every
/// carried fixture of the program (#7147). A fixture judged after `work`
/// is spent is a "could not judge" problem, never a pass.
#[must_use]
pub fn carried_fixture_problems_with(world: &World, mut work: ScanWork) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen: Vec<Option<String>> = Vec::new();
    for (name, e) in crate::setup::operation_order(world) {
        let Some(op) = model::operation_of(world, &e) else {
            continue;
        };
        let setup = crate::setup::effective(world, op.setup.as_deref());
        if seen.contains(&setup) {
            continue;
        }
        seen.push(setup.clone());
        let fixtures = crate::fixture::tagged(world, setup.as_deref());
        if fixtures.is_empty() {
            continue;
        }
        let tool_r = model::find_by_name(world, &op.tool)
            .and_then(|t| model::tool_of(world, &t))
            .map_or(0.0, |t| t.diameter * 0.5);
        // A refused carry is refused by every op's own generation.
        let Ok(Some((origin, body))) =
            crate::rest::entered_body(world, &name, setup.as_deref(), tool_r)
        else {
            continue;
        };
        let to = setup.as_deref().unwrap_or_default();
        for (fname, fe) in fixtures {
            let depth = fixture_depth(world, &fname, &fe, &body, &mut work);
            if work.spent() {
                out.push(format!(
                    "setup '{to}': fixture '{fname}' {FIXTURE_HOLD_NOT_JUDGED} setup '{origin}': the hold check spent its \
                     work budget ({} of {} history reads, {} regions) - the post is held; re-check the hold, or simplify \
                     the fixture mesh or the program",
                    work.used(),
                    work.total(),
                    work.regions()
                ));
            } else {
                match depth {
                    HoldRead::Depth(d) => out.push(format!(
                        "setup '{to}': fixture '{fname}' {FIXTURE_IN_CARRIED} setup '{origin}' ({d:.2} mm deep) - \
                         the part that setup leaves cannot be held as modelled; move the fixture or re-check the hold"
                    )),
                    HoldRead::OpenStock => out.push(format!(
                        "setup '{to}': fixture '{fname}' {FIXTURE_HOLD_NOT_JUDGED} setup '{origin}': the carried stock \
                         keeps no continuous history, so a wall between the column lines was not judged - the post is \
                         held; re-check the hold"
                    )),
                    HoldRead::Clear => {}
                }
            }
        }
    }
    out
}
