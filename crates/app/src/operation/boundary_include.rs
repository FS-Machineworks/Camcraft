//! Step 4 of the area-controls law, the include boundaries (#5640): each
//! include is a union with the area so far. An include on a clearing kind
//! that lies wholly inside the area already machined adds nothing; it was
//! accepted without effect, which reads as a limit that is not there. It
//! is refused by name, with the control that does limit the area.
//!
//! Provenance: our own design notes; the region booleans are the
//! clipper2 bridge (`geo2d`). No vendor material consulted.

use super::boundary::{AreaCtx, Family};
use super::*;

/// Below this (mm^2) an include adds nothing - the law's noise floor.
const AREA_EPS: f64 = 1e-4;

/// The stable core of the refusal of an include that adds no area.
pub const INCLUDE_ADDS_NOTHING: &str = "lies wholly inside the area the operation already machines, so it limits nothing";

/// The include boundaries of `ctx`, united with `area` in order. On a
/// clearing kind an include that adds no area refuses by name.
pub(super) fn apply_includes(mut area: Region, ctx: &AreaCtx) -> Result<Region, GenError> {
    for (i, (mode, b)) in ctx.extra.iter().enumerate() {
        if *mode != BoundaryMode::Include {
            continue;
        }
        if ctx.family == Family::Clearing && b.difference(&area)?.area().abs() < AREA_EPS {
            return Err(GenError::Invalid(format!(
                "include boundary {} {INCLUDE_ADDS_NOTHING} - an include adds area and never limits it; to keep the cut inside that loop, set it as the closed Boundary with its Inside side, or exclude what must stay uncut",
                i + 1
            )));
        }
        area = area.union(b)?;
    }
    Ok(area)
}
