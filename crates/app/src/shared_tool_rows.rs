//! #8143: a tool has one running spindle speed (its `rpm` is the S word of
//! every operation that does not state its own). Operations of one tool that
//! run in setups whose material in force differs (`stock_material::in_force`)
//! pick different rows of the tool's cutting data; one speed then cannot
//! serve both, and the post says so by name instead of running the wrong
//! row. An operation with its own spindle speed does not take the tool's.
//!
//! Provenance: our own post clause over the per-material cutting-data rows;
//! no outside source.

use flecs_ecs::prelude::World;

use crate::tools::WorkMaterial;

/// A tool's name with the first operation seen for each material.
type Seen = Vec<(String, Vec<(Option<WorkMaterial>, String)>)>;

/// One blocking line for each tool whose speed-taking operations (the
/// program's members as they stand) run in materials that pick different
/// rows' rpm. Empty when every such tool has one answer.
#[must_use]
pub fn problems(world: &World) -> Vec<String> {
    // Per tool: the first operation seen for each distinct material.
    let mut by_tool: Seen = Vec::new();
    for (name, e) in &crate::active_program::membership(world).active {
        let Some(op) = crate::model::operation_of(world, e) else { continue };
        if op.spindle_rpm.is_some() {
            continue;
        }
        let m = crate::stock_material::in_force(world, op.setup.as_deref());
        match by_tool.iter_mut().find(|(t, _)| *t == op.tool) {
            Some((_, seen)) if !seen.iter().any(|(sm, _)| *sm == m) => seen.push((m, name.clone())),
            Some(_) => {}
            None => by_tool.push((op.tool.clone(), vec![(m, name.clone())])),
        }
    }
    let mut out = Vec::new();
    for (tool_name, seen) in by_tool {
        let Some(tool) = crate::model::find_by_name(world, &tool_name).and_then(|t| crate::model::tool_of(world, &t)) else {
            continue;
        };
        let rpm_of = |m: Option<WorkMaterial>| crate::cutting_rows::row_in(&tool, m).map_or(tool.rpm, |r| r.rpm);
        if seen.iter().skip(1).all(|(m, _)| rpm_of(*m) == rpm_of(seen[0].0)) {
            continue;
        }
        let list: Vec<String> = seen
            .iter()
            .map(|(m, op)| format!("{op} on {} ({:.0} rpm)", m.map_or("no stated material", WorkMaterial::label), rpm_of(*m)))
            .collect();
        out.push(format!(
            "tool {tool_name} has one spindle speed, but its operations run in materials that pick different rows: {} - \
             give each operation its own spindle speed, or use one tool for each material",
            list.join("; ")
        ));
    }
    out
}
