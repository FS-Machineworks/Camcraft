//! #8143: the chip load of an operation at the speed that POSTS (the row of
//! its setup's material, `cutting_rows::rpm_in`) and the feed it states. A
//! feed that the user chose against another speed can overload the cutter
//! after the speed moves to a row's; the machine check says so by name.
//! Judged only where the posted speed differs from the tool's own and the
//! operation has no speed of its own, so no existing pair is judged anew; and
//! only where every input is stated (the unstated-limit law of `cutting`).
//!
//! Provenance: our own check over the cutting-data table's chip-load window
//! (`camcraft_tools::cutting`, public handbook relations).

use flecs_ecs::prelude::World;

use crate::schema::Operation;
use crate::tools::Tool;

/// The blocking line for `op` (named `name`) at the posted `rpm`, or `None`.
#[must_use]
pub fn problem(world: &World, name: &str, op: &Operation, tool: &Tool, rpm: f64) -> Option<String> {
    if op.spindle_rpm.is_some() || rpm.to_bits() == tool.rpm.to_bits() {
        return None;
    }
    let material = crate::stock_material::in_force(world, op.setup.as_deref())?;
    let (tm, z) = (tool.tool_material?, tool.flutes.filter(|z| *z > 0)?);
    let feed = crate::cutting::feed_of(&op.params).filter(|f| f.is_finite() && *f > 0.0)?;
    let d = if material.router() && tool.kind == crate::tools::ToolKind::Taper { 0.5 * tool.diameter } else { tool.diameter };
    if !(d.is_finite() && d > 0.0 && rpm.is_finite() && rpm > 0.0) || !crate::cutting::tabulated(tool.kind) {
        return None;
    }
    let upper = material.window(tm).fz10.1 * material.chip_scale(d);
    let fz = feed / (rpm * f64::from(z));
    (fz > upper + 1e-9).then(|| {
        format!(
            "{name}: feed {feed:.0} at {rpm:.0} rpm is {fz:.4} mm/tooth, over the {upper:.4} that the table states for {} - lower the feed, or give the operation its own spindle speed (the {} row of tool {} sets the speed)",
            material.label(),
            material.label(),
            op.tool
        )
    })
}
