//! Per-setup fixture clearance report (#7223): minimum signed distance
//! from cutter, shank, holder, and spindle housing to each fixture's
//! exact collision geometry (closed triangle mesh when available, else
//! collision box), per operation and per drill hole.
//!
//! Reads the same workholding list (`fixture::for_each_workholding_box`),
//! meshes (`fixture::meshes_for`), mill tool/neck/holder stack (`tool_body`,
//! `verify::steel_stack`), arc chord flattening, and rotary axis
//! (`fixture::rotary_axis_of`) as the post gate (`fixture_struck::op_hits`),
//! and folds lathe-holder and picked-tool steel laws so operations blocked
//! by the post gate never report `Pass`.
//!
//! Provenance: our own report over `camcraft_sim::verify::clearance`;
//! no vendor material consulted.

use flecs_ecs::prelude::*;

use crate::fixture::{self, FixtureBox, MeshedFixture};
use crate::fixture_struck::housing_of;
use crate::operation::{self, OpStatus};
use crate::verify::clearance::{path_clearance_to_fixture, FixtureClearance};
use crate::verify::FixturePart;
use crate::{active_program, model, setup};

#[path = "fixture_clearance_gate.rs"]
mod gate;
#[path = "fixture_clearance_threshold.rs"]
mod threshold;
#[path = "fixture_clearance_view.rs"]
mod view;

pub use threshold::{
    set_stored_thresholds, set_threshold, stored_thresholds, threshold_of, validate_threshold,
    FixtureClearanceThreshold, SetFixtureClearanceThreshold, DEFAULT_THRESHOLD_MM, MAX_THRESHOLD_MM,
};
pub use view::part_word;

/// Overall verdict for a setup or program clearance report.
/// `Pass` is returned ONLY when every operation and fixture was checked
/// cleanly with no collisions and no clearances below threshold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearanceStatus {
    Pass,
    Warning,
    Collision,
    NotChecked,
}

impl ClearanceStatus {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Warning => "warning",
            Self::Collision => "collision",
            Self::NotChecked => "not_checked",
        }
    }
}

/// One `(operation, fixture)` clearance reading.
#[derive(Clone, Debug, PartialEq)]
pub struct FixtureClearanceEntry {
    pub fixture: String,
    pub clearance: FixtureClearance,
    pub below_threshold: bool,
    pub collision: bool,
}

/// Clearance report for one operation across all fixtures in its setup.
#[derive(Clone, Debug, PartialEq)]
pub struct OpClearanceReport {
    pub key: String,
    pub name: String,
    pub tool: String,
    pub checked: bool,
    pub not_checked_reason: Option<String>,
    pub entries: Vec<FixtureClearanceEntry>,
}

/// A non-collision clearance below the configured threshold.
#[derive(Clone, Debug, PartialEq)]
pub struct ClearanceWarning {
    pub setup: Option<String>,
    pub op_key: String,
    pub op_name: String,
    pub fixture: String,
    pub part: FixturePart,
    pub distance_mm: f64,
    pub threshold_mm: f64,
    pub move_index: usize,
    pub hole: Option<usize>,
    pub message: String,
}

/// An operation, fixture, or setup scope that could not be checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearanceNotChecked {
    pub setup: Option<String>,
    pub op_key: Option<String>,
    pub reason: String,
}

/// Clearance report for one setup context.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupClearanceReport {
    pub setup: Option<String>,
    pub threshold_mm: f64,
    pub fixtures: Vec<String>,
    pub operations: Vec<OpClearanceReport>,
    pub warnings: Vec<ClearanceWarning>,
    pub not_checked: Vec<ClearanceNotChecked>,
    pub status: ClearanceStatus,
}

/// Clearance report across all setups in program order.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgramClearanceReport {
    pub setups: Vec<SetupClearanceReport>,
    pub warnings: Vec<ClearanceWarning>,
    pub not_checked: Vec<ClearanceNotChecked>,
    pub status: ClearanceStatus,
}

/// Format a move/hole location consistently across reports and warnings.
#[must_use]
pub fn location_label(move_index: usize, hole: Option<usize>) -> String {
    match hole {
        Some(h) => format!("hole {h}, move {move_index}"),
        None => format!("move {move_index}"),
    }
}

/// Compute the clearance report for one setup using its configured threshold.
#[must_use]
pub fn for_setup(world: &World, declared: Option<&str>) -> SetupClearanceReport {
    for_setup_with_threshold(world, declared, threshold_of(world, declared))
}

/// Compute the clearance report for one setup using an explicit `threshold_mm`.
#[must_use]
pub fn for_setup_with_threshold(
    world: &World,
    declared: Option<&str>,
    threshold_mm: f64,
) -> SetupClearanceReport {
    let target = setup::effective(world, declared);
    let ctx = target.as_deref();
    let threshold_mm = validate_threshold(threshold_mm).unwrap_or(DEFAULT_THRESHOLD_MM);

    let mut named_boxes: Vec<(String, FixtureBox, bool)> = Vec::new();
    fixture::for_each_workholding_box(world, ctx, |name, b, fixed| {
        named_boxes.push((name.to_owned(), b, fixed));
    });
    let meshes: Vec<MeshedFixture> = fixture::meshes_for(world, ctx);
    let fixtures: Vec<String> = named_boxes.iter().map(|(n, _, _)| n.clone()).collect();

    let mut not_checked: Vec<ClearanceNotChecked> = Vec::new();
    for unreadable in fixture::unreadable_for(world, ctx) {
        not_checked.push(ClearanceNotChecked {
            setup: target.clone(),
            op_key: None,
            reason: format!("fixture '{unreadable}' has no finite collision geometry"),
        });
    }

    let ops: Vec<(String, Entity)> = active_program::active(world)
        .into_iter()
        .filter(|(_, e)| {
            let op_setup = model::operation_of(world, e).and_then(|o| o.setup);
            setup::effective(world, op_setup.as_deref()) == target
        })
        .collect();

    if fixtures.is_empty() {
        not_checked.push(ClearanceNotChecked {
            setup: target.clone(),
            op_key: None,
            reason: "no fixtures in setup".to_owned(),
        });
    }
    if ops.is_empty() {
        not_checked.push(ClearanceNotChecked {
            setup: target.clone(),
            op_key: None,
            reason: "no active operations in setup".to_owned(),
        });
    }

    let spindle = housing_of(crate::machine::of_setup(world, ctx).1.as_ref());
    let mut operations = Vec::with_capacity(ops.len());
    let mut warnings = Vec::new();
    let mut any_collision = false;

    for (key, e) in ops {
        let name = model::operation_label(world, &key, &e);
        let Some(op) = model::operation_of(world, &e) else {
            let reason = format!("{name}: operation record is missing");
            not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
            operations.push(OpClearanceReport { key, name, tool: String::new(), checked: false, not_checked_reason: Some(reason), entries: Vec::new() });
            continue;
        };
        let tool_name = op.tool.clone();
        let status = operation::status_of(world, &e);
        let cache = model::toolpath_of(world, &e);
        if status != OpStatus::Ok || cache.is_none() {
            let reason = format!("{name}: toolpath is not current ({status:?})");
            not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
            operations.push(OpClearanceReport { key, name, tool: tool_name, checked: false, not_checked_reason: Some(reason), entries: Vec::new() });
            continue;
        }
        let Some(cache) = cache else { continue };
        if fixtures.is_empty() {
            operations.push(OpClearanceReport { key, name, tool: tool_name, checked: false, not_checked_reason: Some("no fixtures in setup".to_owned()), entries: Vec::new() });
            continue;
        }
        let Some((tool_entity, tool)) = model::find_by_name(world, &op.tool)
            .and_then(|t| model::tool_of(world, &t).map(|d| (t, d)))
        else {
            let reason = format!("{name}: tool '{}' not found", op.tool);
            not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
            operations.push(OpClearanceReport { key, name, tool: tool_name, checked: false, not_checked_reason: Some(reason), entries: Vec::new() });
            continue;
        };
        let stored = tool.geom();
        let neck = crate::tool_cutter::neck_of(world, &tool_entity, &tool);
        let (tool, body) = match crate::tool_body::judged(world, &tool_entity, tool) {
            Ok(v) => v,
            Err(why) => {
                let reason = format!("{name}: tool {}: {why}", op.tool);
                not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
                operations.push(OpClearanceReport { key, name, tool: tool_name, checked: false, not_checked_reason: Some(reason), entries: Vec::new() });
                continue;
            }
        };
        let neck = camcraft_tools::neck::shank_with_body(&stored, body.as_ref(), neck);
        let holder = crate::tool_body::stack(&tool.geom(), body.as_ref()).with_neck(neck);
        let geom = crate::undercut::fixture_geom(&tool);
        let stack = crate::verify::steel_stack(&geom, &holder, spindle);
        let rot_axis = fixture::rotary_axis_of(world, &op);
        let lathe = crate::tool_body_lathe::clearance_of(world, &tool_entity);
        let is_turning = gate::is_turning_op(&op, lathe.as_deref());

        let mut entries = Vec::with_capacity(named_boxes.len());
        let mut op_incomplete: Option<String> = None;
        let mut op_collision = false;

        for (fname, fbox, is_fixed) in &named_boxes {
            let twins = named_boxes.iter().filter(|(_, o, _)| o == fbox).count();
            let mut owners = meshes.iter().filter(|m| m.aabb == *fbox);
            let mesh_ref = match (twins, owners.next(), owners.next()) {
                (1, Some(m), None) => m.mesh().ok(),
                _ => None,
            };
            let extra_hits = match gate::extra_fixture_hits(
                world, &op, &cache.path, &tool, lathe.as_deref(), fbox, *is_fixed,
            ) {
                Ok(h) => h,
                Err(why) => {
                    let reason = format!("{name}: {why}");
                    not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
                    op_incomplete.get_or_insert(reason);
                    Vec::new()
                }
            };
            let raw = path_clearance_to_fixture(
                &cache.path, &stack, fbox, mesh_ref, *is_fixed, rot_axis.as_ref(), operation::GOUGE_TOL,
            );
            let Some(cl) = gate::fold_extra_hits(raw, &cache.path, &extra_hits, mesh_ref.is_some()) else {
                let reason = format!("{name}: could not judge clearance to '{fname}'");
                not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
                op_incomplete.get_or_insert(reason);
                continue;
            };
            if cl.unjudged_moves > 0 {
                let reason = format!("{name}: {} move(s) unjudged against '{fname}'", cl.unjudged_moves);
                not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
                op_incomplete.get_or_insert(reason);
            }
            let collision = cl.min_distance_mm < 0.0;
            let below_threshold = !collision && !is_turning && cl.min_distance_mm < threshold_mm;
            if collision {
                any_collision = true;
                op_collision = true;
            }
            if below_threshold {
                let loc = location_label(cl.move_index, cl.hole);
                let msg = format!(
                    "{name}: {} clears '{fname}' by {:.3} mm (below {threshold_mm:.3} mm threshold) at {loc}",
                    part_word(cl.min_part),
                    cl.min_distance_mm
                );
                warnings.push(ClearanceWarning {
                    setup: target.clone(), op_key: key.clone(), op_name: name.clone(),
                    fixture: fname.clone(), part: cl.min_part, distance_mm: cl.min_distance_mm,
                    threshold_mm, move_index: cl.move_index, hole: cl.hole, message: msg,
                });
            }
            entries.push(FixtureClearanceEntry { fixture: fname.clone(), clearance: cl, below_threshold, collision });
        }
        if is_turning && !op_collision {
            let reason = format!("{name}: turning clearance distance is not computed (collision gate checked)");
            not_checked.push(ClearanceNotChecked { setup: target.clone(), op_key: Some(key.clone()), reason: reason.clone() });
            op_incomplete.get_or_insert(reason);
        }
        operations.push(OpClearanceReport {
            key, name, tool: tool_name,
            checked: op_incomplete.is_none() && !entries.is_empty(),
            not_checked_reason: op_incomplete, entries,
        });
    }

    let status = if any_collision {
        ClearanceStatus::Collision
    } else if !not_checked.is_empty() {
        ClearanceStatus::NotChecked
    } else if !warnings.is_empty() {
        ClearanceStatus::Warning
    } else {
        ClearanceStatus::Pass
    };

    SetupClearanceReport { setup: target, threshold_mm, fixtures, operations, warnings, not_checked, status }
}

/// Compute the clearance report across all setups in program order.
#[must_use]
pub fn program(world: &World) -> ProgramClearanceReport {
    program_with_threshold(world, None)
}

/// Compute the clearance report across all setups, optionally overriding
/// every setup's threshold with `override_mm`.
#[must_use]
pub fn program_with_threshold(world: &World, override_mm: Option<f64>) -> ProgramClearanceReport {
    let names = setup::names(world);
    let contexts: Vec<Option<String>> = if names.is_empty() {
        vec![None]
    } else {
        names.into_iter().map(Some).collect()
    };
    let setups: Vec<SetupClearanceReport> = contexts
        .iter()
        .map(|s| match override_mm {
            Some(mm) => for_setup_with_threshold(world, s.as_deref(), mm),
            None => for_setup(world, s.as_deref()),
        })
        .collect();
    let warnings: Vec<ClearanceWarning> = setups.iter().flat_map(|s| s.warnings.iter().cloned()).collect();
    let not_checked: Vec<ClearanceNotChecked> = setups.iter().flat_map(|s| s.not_checked.iter().cloned()).collect();
    let status = if setups.iter().any(|s| s.status == ClearanceStatus::Collision) {
        ClearanceStatus::Collision
    } else if !not_checked.is_empty() || setups.is_empty() {
        ClearanceStatus::NotChecked
    } else if !warnings.is_empty() {
        ClearanceStatus::Warning
    } else {
        ClearanceStatus::Pass
    };
    ProgramClearanceReport { setups, warnings, not_checked, status }
}

/// Non-blocking clearance warning messages for a posted mount's setups.
#[must_use]
pub fn warnings_for_setups(world: &World, setups: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let list: Vec<Option<&str>> = if setup::names(world).is_empty() || setups.is_empty() {
        vec![None]
    } else {
        setups.iter().map(|s| Some(s.as_str())).collect()
    };
    for s in list {
        let rep = for_setup(world, s);
        for w in rep.warnings {
            if !out.contains(&w.message) {
                out.push(w.message);
            }
        }
    }
    out
}
