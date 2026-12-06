//! Live first-traverse clearance recheck against current workholding and
//! geometry without regenerating the cached toolpath (#5769).
//!
//! Provenance: our own post-gate recheck over the existing first-traverse
//! laws (`first_traverse`, `first_traverse_posed`, `carried_stock`); no
//! vendor material consulted.

use flecs_ecs::prelude::{Entity, World};

use crate::cl::Toolpath;
use crate::fixture::FixtureBox;
use crate::machine::AxisLimits;
use crate::model;
use crate::verify::Warning;

use super::first_traverse::{
    Over, Turned, answers, judge, local_start_path, mill_order, rides_of, rotaries_of,
    tilted_stock_top, turned_axis,
};
use super::{OpFrame, OpParams, Operation, SrcRef};

/// Live first-traverse clearance verdicts for one generated operation
/// against the setup's current workholding and geometry (#5769).
///
/// Returns `None` when live evaluation cannot complete cleanly so callers
/// preserve the cached verdicts instead of failing open.
fn live_warnings(
    world: &World,
    op_name: &str,
    op: &Operation,
    path: &Toolpath,
) -> Option<Vec<Warning>> {
    if path.moves.is_empty() {
        return Some(Vec::new());
    }
    let tool = model::find_by_name(world, &op.tool).and_then(|t| model::tool_of(world, &t))?;
    let lathe_tool = matches!(
        tool.kind,
        crate::tools::ToolKind::Turning
            | crate::tools::ToolKind::Groove
            | crate::tools::ToolKind::Thread
            | crate::tools::ToolKind::Form
    );
    let setup = op.setup.as_deref();
    let machine_kind = crate::part_in_spindle::work_kind(world, setup);
    let mill_order = mill_order(machine_kind, lathe_tool, &op.params)
        || super::rotary_traverse::mill_post_rotary(machine_kind, lathe_tool, &op.params, path);
    let mill_post_cross = machine_kind == crate::machine::Kind::MillTurn
        && !lathe_tool
        && matches!(&op.params, OpParams::Drill { cross, .. } if !cross.is_empty());
    let opframe = OpFrame::of(op);
    let frame = opframe.checked_frame().ok()?;
    let mill = if frame.is_some() { mill_order } else { mill_order || mill_post_cross };
    if !answers(&op.params, mill) {
        return Some(Vec::new());
    }
    let hs = super::resolve_params_folded(world, setup, Some(&op.src), &op.params, frame.as_ref()).ok()?;
    let clearance = hs.clearance - frame.as_ref().map_or(0.0, |f| f.origin.z);
    let material = opframe.material_of(world, &op.src).ok()?;
    let carried = super::carried_stock::judged(world, op_name, setup, tool.diameter * 0.5).ok()?;
    let mut stock_facets = (!matches!(op.src, SrcRef::Stock))
        .then(|| {
            let name = crate::setup::stock_entity_name(world, setup);
            model::find_by_name(world, &name).and_then(|e| model::world_facets(world, &e))
        })
        .flatten();
    let mut stock_aabb = model::stock_world_aabb_for(world, setup).map(|b| (b.min, b.max));
    if let Some((facets, aabb)) = carried.stock {
        stock_facets = Some(facets);
        stock_aabb = Some(aabb);
    }
    let stock_top = match frame.as_ref() {
        Some(f) => tilted_stock_top(f, stock_aabb, &material.facets),
        None => material.top.max(stock_aabb.map(|(_, b)| b.z).unwrap_or(f64::NEG_INFINITY)),
    };
    let (names, fixtures): (Vec<String>, Vec<FixtureBox>) =
        crate::fixture::named_boxes_for(world, setup).into_iter().unzip();
    let workholding = crate::fixture::workholding_for(world, setup);
    let rotary_axis = crate::fixture::rotary_axis_of(world, op);
    let mounted = crate::machine::of_setup(world, setup).1;
    let machine_rotaries = mounted.as_ref().map(|m| {
        let rot: Vec<_> = m.axes.iter().filter(|a| a.rotary).cloned().collect();
        (m.model.clone(), rot)
    });
    let z_stroke = mounted
        .as_ref()
        .and_then(|m| m.axis(2))
        .and_then(AxisLimits::program_travel)
        .map(|(lo, hi)| (hi - lo).abs())
        .filter(|s| s.is_finite());
    let (_, wcs_origin) = crate::posting::wcs_context(world, setup);
    let turned_axis = turned_axis(&op.params, mill_order, rotary_axis, &material.facets).ok()?;
    let post_order = super::first_traverse_posed::post_order(world, setup, &op.params);
    let rots = rotaries_of(machine_rotaries.as_ref());
    let posed_turn = if post_order.first {
        None
    } else {
        super::first_traverse_posed::turn_of(&op.params, mill_order, rots, wcs_origin).ok()?
    };
    let rides = if turned_axis.is_some() || posed_turn.is_some() {
        rides_of(stock_facets.as_deref(), stock_aabb, &material.facets)
    } else {
        Vec::new()
    };
    let turned = turned_axis.map(|axis| Turned {
        axis,
        rides: &rides,
        turning: &workholding.0,
        fixed: &workholding.1,
    });
    let local;
    let judged_path = match frame.as_ref() {
        Some(f) => {
            local = local_start_path(path, f);
            &local
        }
        None => path,
    };
    let over = Over {
        stock_top,
        fixtures: &fixtures,
        names: &names,
        rotaries: rots,
        turned,
        clearance,
        z_stroke,
    };
    let mut warns = Vec::new();
    judge(judged_path, &op.params, mill, frame.as_ref(), &over, &mut warns);
    let posed = super::first_traverse_posed::Posed {
        turn: posed_turn,
        rides: &rides,
        fixtures: &fixtures,
        names: &names,
        clearance,
        rotaries: rots,
    };
    super::first_traverse_posed::judge(judged_path, &op.params, frame.as_ref(), &posed, &mut warns);
    Some(warns)
}

/// Cache-backed operation warnings updated with live first-traverse
/// clearance verdicts against current workholding and geometry (#5769).
///
/// Drops cached `FirstTraverseLow` / `FirstTraverseUnderTable` verdicts
/// only when [`live_warnings`] completes cleanly, then merges the live
/// verdicts in. On any incomplete live read, preserves `cached` unchanged.
#[must_use]
pub fn effective_warnings(
    world: &World,
    op_name: &str,
    op: &Operation,
    path: &Toolpath,
    cached: &[Warning],
) -> Vec<Warning> {
    let Some(live) = live_warnings(world, op_name, op, path) else {
        return cached.to_vec();
    };
    let mut out: Vec<Warning> = cached
        .iter()
        .filter(|w| {
            !matches!(
                w,
                Warning::FirstTraverseLow { .. } | Warning::FirstTraverseUnderTable { .. }
            )
        })
        .cloned()
        .collect();
    for w in live {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// [`effective_warnings`] for an operation entity in `world` (#5769).
#[must_use]
pub fn entity_warnings(world: &World, entity: &Entity) -> Vec<Warning> {
    let Some(cache) = model::toolpath_of(world, entity) else {
        return Vec::new();
    };
    let Some(op) = model::operation_of(world, entity) else {
        return cache.warnings;
    };
    let Some(op_name) = model::name_of(world, entity) else {
        return cache.warnings;
    };
    effective_warnings(world, &op_name, &op, &cache.path, &cache.warnings)
}
