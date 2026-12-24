//! Probe target and clearance resolution for a setup's managed "Probe work offset" operation (#6645, #8619).
//! Provenance: our own job-collection helper over carried and declared stock; general CNC probing practice.

use flecs_ecs::prelude::World;

use crate::machining2d::GenError;
use crate::model;

use super::carried_stock::Incoming;
use super::{OpParams, ResolvedHeights};

/// Resolves the probe target and minimum clearance height when `op_name` is
/// a setup-managed "Probe work offset" operation.
pub(super) fn resolve(
    world: &World,
    op_name: &str,
    setup: Option<&str>,
    tool_radius: f64,
    incoming: Option<(&Incoming, bool)>,
    params: &mut OpParams,
    hs: &mut ResolvedHeights,
) -> Result<(), GenError> {
    let is_setup_probe = !op_name.is_empty()
        && model::find_by_name(world, op_name)
            .is_some_and(|e| model::operation_meta_of(world, &e).setup_work_offset_probe);
    if is_setup_probe && let OpParams::Probe { target, .. } = params {
        if let Some((incoming, distrust_prior)) = incoming {
            if distrust_prior {
                return Err(GenError::Invalid(format!(
                    "{op_name}: setup-managed 'Probe work offset' cannot use declared stock beyond carried stock from '{}'",
                    incoming.origin.as_deref().unwrap_or("prior setup")
                )));
            }
            let ((bmin, bmax), dexel) = crate::rest::carried_stock_body(
                world,
                op_name,
                setup,
                tool_radius,
                incoming.block,
            )
            .map_err(|e| GenError::Invalid(format!("{op_name}: {e}")))?
            .ok_or_else(|| {
                GenError::Invalid(format!(
                    "{op_name}: setup-managed 'Probe work offset' has no verified incoming carried stock"
                ))
            })?;
            let cx = 0.5 * (bmin.x + bmax.x);
            let cy = 0.5 * (bmin.y + bmax.y);
            let top_z = crate::stock_sim::Columns::of_grid(&dexel)
                .top_over(crate::geo2d::Point2::new(cx, cy))
                .filter(|z| z.is_finite() && *z > bmin.z)
                .ok_or_else(|| {
                    GenError::Invalid(format!(
                        "{op_name}: incoming carried stock has no solid top surface at probe center ({cx:.2}, {cy:.2})"
                    ))
                })?;
            *target = [cx, cy, top_z];
            hs.clearance = hs.clearance.max(top_z + 25.0);
        } else {
            let (pt, stock_top) = crate::commands::setup_probe::stock_surface_target(world, setup)
                .map_err(|e| GenError::Invalid(format!("{op_name}: {e}")))?;
            *target = pt;
            hs.clearance = hs.clearance.max(stock_top + 25.0);
        }
    }
    Ok(())
}
