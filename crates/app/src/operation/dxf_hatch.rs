//! #10168: side Auto where the outline of a part can be a HATCH only.
//!
//! Import cuts no HATCH, so the nesting of the closed chains does not know its boundary. A hole in
//! such an outline reads as an outside. Import keeps the boundary (`geometry::sketch_hatch`), and
//! the cut asks when a contour stands in one that no contour draws. A fill in a drawn outline asks
//! nothing.
//!
//! Provenance: our own reading of our own sketch data; no vendor material.

use flecs_ecs::prelude::World;

use crate::geometry::sketch_chains::ChainId;
use crate::geometry::sketch_hatch::HatchFault;
use crate::sketch_data::SketchData;

use super::dxf_outline::Place;

/// What to do about it, for an operation with a side on each chain.
pub(super) const WAY_OUT: &str =
    "Draw each outline of the part as lines and delete the HATCH, or choose Inside or Outside for this chain (per-chain side)";
/// 2D Chamfer has one Side for all its chains.
pub(super) const CHAMFER_WAY_OUT: &str = "Draw each outline of the part as lines and delete the HATCH, or set the Side of the operation: \
     Outside for the outlines and the islands that stay, Inside for the holes, each in its own operation";
/// A laser has no side to state.
pub(super) const LASER_WAY_OUT: &str =
    "Draw each outline of the part as lines and delete the HATCH: a laser profile has no side for one chain";

/// Why a skipped HATCH makes the role of the closed chain `id` of `data` not sure, as one sentence.
pub(crate) fn unsure_chain(data: &SketchData, id: ChainId) -> Option<String> {
    let doubt = data.hatch_doubt(id)?;
    let layer = &data.summary().hatches.get(doubt.hatch)?.layer;
    Some(match doubt.why {
        HatchFault::Undrawn { lo, hi } => {
            let place = Place::of(data).span(lo, hi);
            format!("the drawing has a HATCH on layer '{layer}' {place}, this contour stands in its boundary, and no contour is drawn on that boundary.")
        }
        HatchFault::Round { lo, hi } => {
            let place = Place::of(data).span(lo, hi);
            format!("the drawing has a HATCH on layer '{layer}', the fill {place} goes round this contour or round one that it stands in, and no contour is drawn on its boundary.")
        }
        HatchFault::Unread => {
            format!("the drawing has a HATCH on layer '{layer}' whose boundary cannot be read, and that boundary can be an outline that is not drawn.")
        }
        HatchFault::TooComplex => format!("the drawing is too large to compare the boundary of the HATCH on layer '{layer}' with its contours."),
    })
}

/// [`unsure_chain`] for the profile `name` of the document.
pub(super) fn unsure_in(world: &World, name: &str, id: ChainId) -> Option<String> {
    unsure_chain(&crate::sketch::find(world, name)?.1.data, id)
}
