//! #8143: the chip load of an operation at the speed that POSTS (the row of
//! its setup's material, `cutting_rows::rpm_in`, or the operation's own) and
//! the feed it states, judged every time for every operation that spins the
//! spindle and that the table speaks for: a milling cutter by feed per tooth
//! (with the radial chip thinning its engagement allows), a twist, spot or
//! center drill by feed per revolution against twice the table's start
//! (`drill_data::FEED_CEILING_SHARE`). A tap's feed is its pitch times the
//! speed by construction (generation reads the same speed, and the stamp
//! digests it), so it is not judged here. Judged only where every input is
//! stated (the unstated-limit law of `cutting`). A feed the user typed is
//! kept, and judged like any other.
//!
//! Provenance: our own check over the cutting-data tables
//! (`camcraft_tools::cutting`, `drill_data`; public handbook relations).

use flecs_ecs::prelude::World;

use crate::schema::Operation;
use crate::tools::{Tool, ToolKind};

/// The blocking line for `op` (named `name`) at the posted `rpm`, or `None`.
#[must_use]
pub fn problem(world: &World, name: &str, op: &Operation, tool: &Tool, rpm: f64) -> Option<String> {
    let material = crate::stock_material::in_force(world, op.setup.as_deref())?;
    let tm = tool.tool_material?;
    if !(rpm.is_finite() && rpm > 0.0) {
        return None;
    }
    let (feed, limit, unit, per) = if crate::cutting_hole::tabulated(tool.kind) {
        let feed = crate::cutting_hole::hole_feed(&op.params)?;
        let fd = crate::cutting_hole::feed_diameter(tool);
        let mut start = camcraft_tools::drill_data::feed_per_rev(material, tm, fd)?;
        if tool.kind == ToolKind::SpotDrill {
            start *= camcraft_tools::drill_data::SPOT_FEED_SHARE;
        }
        (feed, start * camcraft_tools::drill_data::FEED_CEILING_SHARE, "mm/rev", feed / rpm)
    } else if crate::cutting::tabulated(tool.kind) {
        let z = tool.flutes.filter(|z| *z > 0)?;
        let feed = crate::cutting::feed_of(&op.params)?;
        let d = if material.router() && tool.kind == ToolKind::Taper { 0.5 * tool.diameter } else { tool.diameter };
        if !(d.is_finite() && d > 0.0) {
            return None;
        }
        let thin = crate::cutting::engagement(&op.params, tool.diameter)
            .map_or(1.0, |(_, ae)| camcraft_tools::cutting::thinning_factor(ae / tool.diameter));
        (feed, material.window(tm).fz10.1 * material.chip_scale(d) / thin, "mm/tooth", feed / (rpm * f64::from(z)))
    } else {
        return None;
    };
    (feed.is_finite() && feed > 0.0 && per > limit + 1e-9).then(|| {
        format!(
            "{name}: feed {feed:.0} at {rpm:.0} rpm is {per:.4} {unit}, over the {limit:.4} that the table allows for {} - lower the feed, or give the operation its own spindle speed (the {} row of tool {} sets the speed)",
            material.label(),
            material.label(),
            op.tool
        )
    })
}
