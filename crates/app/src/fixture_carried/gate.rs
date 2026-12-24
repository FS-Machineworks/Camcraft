//! The post-gate reading of one carried fixture (#321, #8503).
//!
//! Provenance: the same as the parent module (our own design; plain
//! re-clamp practice from machine-tool handbooks). No vendor material
//! consulted.

use flecs_ecs::prelude::{Entity, World};

use super::{
    CARRIED_CONTACT_TOL, FIXTURE_HOLD_NOT_JUDGED, FIXTURE_IN_CARRIED, MESH_VISIT_BUDGET, box_depth,
    material, mesh_penetration_within, penetration_within, scan,
};
use crate::fixture::{FIXTURE_HIT_TOL, FixtureBox};
use crate::geometry::Point3;
use crate::model;
use crate::stock_sim::{Body, SCAN_WORK_BUDGET, ScanWork};
use camcraft_sim::fixture_mesh::{FixtureMesh, PrismReading};

/// Clear, a proven depth (mm), or steel within one cell of material on a
/// stock with no continuous history (#8503). That last one is not a depth.
enum HoldRead {
    Clear,
    Depth(f64),
    OpenStock,
}

/// `b`, one cell wider each way in X and Y.
fn one_cell_wider(body: &Body, b: &FixtureBox) -> FixtureBox {
    let c = body.dex.cell;
    FixtureBox {
        min: Point3::new(b.min.x - c, b.min.y - c, b.min.z),
        max: Point3::new(b.max.x + c, b.max.y + c, b.max.z),
    }
}

/// How far column `k`'s material rises or falls to the next column, in
/// millimetres (#8503). A tilted face sits above both column centres, so
/// the centre-line span alone misses steel in that ridge. A step taller
/// than four cells is not this slope: a pad that large holds a vise whose
/// floor only touches the part.
fn slope_pad(body: &Body, k: usize) -> f64 {
    let d = &body.dex;
    let (i, j) = (k % d.nx, k / d.nx);
    let mut pad = 0.0_f64;
    for (u, v) in [
        (i.wrapping_sub(1), j),
        (i + 1, j),
        (i, j.wrapping_sub(1)),
        (i, j + 1),
    ] {
        let n = if u < d.nx && v < d.ny {
            u + v * d.nx
        } else {
            k
        };
        if body.empty_at(n) {
            continue;
        }
        for s in [
            d.top_at(n) - d.top_at(k),
            body.floor_at(n) - body.floor_at(k),
        ] {
            if s.abs() <= 4.0 * d.cell {
                pad = pad.max(s.abs());
            }
        }
    }
    pad
}

/// The box within one cell of material, on stock with no continuous
/// history (#8503): the broad phase of [`open_wall`]. In Z the box also
/// grows by [`slope_pad`], so a ridge above the column centres is near.
/// A flat stock adds nothing, and a recorded history stays clear here:
/// the boundary scan reads a wall the columns miss.
fn open_neighbour(body: &Body, b: &FixtureBox) -> bool {
    if body.has_continuous_history() {
        return false;
    }
    let wide = one_cell_wider(body, b);
    scan(body, &wide, |k, _, _, found| {
        if found.is_some() {
            return None; // one near column is enough
        }
        let pad = slope_pad(body, k);
        let grown = FixtureBox {
            min: Point3::new(wide.min.x, wide.min.y, b.min.z - pad),
            max: Point3::new(wide.max.x, wide.max.y, b.max.z + pad),
        };
        let d = box_depth(body, &grown, k);
        (d.is_finite() && d > FIXTURE_HIT_TOL).then_some(1.0)
    })
    .is_some()
}

/// Steel of `mesh` within one cell of a material column, on stock with no
/// continuous history (#8503). The material of a column ends less than
/// one cell from its centre, and the span grows by the slope to the next
/// columns, so a wall or a ridge that stands in the part is that near.
/// Steel more than one cell clear, and more than that slope above or
/// below, never is. A prism that is not read (budget spent) counts as near.
fn open_wall(body: &Body, b: &FixtureBox, mesh: &FixtureMesh, budget: &mut u64) -> bool {
    if body.has_continuous_history() {
        return false;
    }
    let c = body.dex.cell;
    scan(body, &one_cell_wider(body, b), |k, p, _, found| {
        if found.is_some() {
            return None; // one near column is enough
        }
        let pad = slope_pad(body, k);
        let mut near = |&span: &(f64, f64)| {
            let (x, y) = ((p.x - c, p.x + c), (p.y - c, p.y + c));
            let grown = (span.0 - pad, span.1 + pad);
            mesh.steel_in_prism(x, y, grown, CARRIED_CONTACT_TOL, budget) != PrismReading::Clear
        };
        material(body, k).iter().any(&mut near).then_some(1.0)
    })
    .is_some()
}

/// One fixture's depth in `body`: the box flags, the mesh judges what it
/// flagged (#1530). A coarse-fidelity fixture (#864) or a mesh that
/// refuses keeps the box verdict, logged. On stock with no continuous
/// history, one rule holds for each shape (#8503): a fixture with no
/// proven depth is named as not judged only within one cell of material.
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
    let boxed = penetration_within(body, &b, work);
    if boxed.is_none() && !open_neighbour(body, &b) {
        return HoldRead::Clear;
    }
    let by_box = boxed.map_or(HoldRead::OpenStock, HoldRead::Depth);
    if crate::model_fidelity::chord_of(world, fe).is_some() {
        return by_box;
    }
    let Some(tris) = model::world_facets(world, fe) else {
        return by_box;
    };
    match FixtureMesh::build(&tris) {
        Ok(mesh) => {
            let mut budget = MESH_VISIT_BUDGET;
            let read = match boxed {
                Some(_) => mesh_penetration_within(body, &b, &mesh, &mut budget, work),
                None => None, // no column in the box: only the near wall is open
            };
            let hold = match read {
                Some(d) => HoldRead::Depth(d),
                None if open_wall(body, &b, &mesh, &mut budget) => HoldRead::OpenStock,
                None => HoldRead::Clear,
            };
            if budget == 0 {
                tracing::info!(fixture = %fname, "carried-stock hold partly judged by the bounding box: the mesh visit budget ran out");
            }
            hold
        }
        Err(why) => {
            tracing::info!(fixture = %fname, "carried-stock hold judged by the bounding box: {why}");
            by_box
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
                        "setup '{to}': fixture '{fname}' {FIXTURE_HOLD_NOT_JUDGED} setup '{origin}': that stock keeps \
                         no continuous history (its stock model is not a closed mesh, or the part is tilted between the \
                         setups), so steel within one grid cell ({:.3} mm) of it, contact included, is not judged - the \
                         post is held; use a stock model with a closed mesh or a box stock, or give '{to}' its own stock",
                        body.dex.cell
                    )),
                    HoldRead::Clear => {}
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Triangle, cube};

    /// A prism that is not read counts as near (#8503). Budget 0 spends
    /// the first visit, so the reading is unread, not clear.
    #[test]
    fn an_unread_prism_near_open_stock_counts_as_near() {
        let mut dex = crate::stock_sim::Dexel::block(0.0, 0.0, 4.0, 4.0, 10.0, 1.0).expect("block");
        dex.set(0, 9.0);
        let body = crate::stock_sim::Body::on_floor(dex, 0.0);
        assert!(!body.has_continuous_history());
        let plate = cube(Point3::new(0.0, 0.0, 8.0), Point3::new(2.0, 2.0, 12.0));
        let facets: Vec<Triangle> = plate.facets.iter().copied().collect();
        let mesh = FixtureMesh::build(&facets).expect("mesh");
        let b = FixtureBox {
            min: Point3::new(0.0, 0.0, 8.0),
            max: Point3::new(2.0, 2.0, 12.0),
        };
        let mut budget = 0;
        assert!(open_wall(&body, &b, &mesh, &mut budget));
    }
}
