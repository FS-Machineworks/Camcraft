//! 2D Pocket under the V2 path planner (#7786): the job's inputs for
//! `machining2d::pocket_v2`, each option that the V2 planner does not
//! honour refused by name, and the mark that holds the post.
//! Provenance: our own design record `docs/decisions/7786-v2-pocket.md`.

use crate::geo2d::Region;
use crate::machining2d::{self, CornerRelief, GenError, PassStart, PocketParams, V2_POCKET};

use super::v2_contour::{V2_EXPERIMENTAL, common_refusal};

/// The options of the operation that live outside [`PocketParams`].
pub(super) struct Extras<'a> {
    pub floor_stock: f64,
    pub tilted: bool,
    pub yawed: bool,
    pub sketch: bool,
    pub boundary: bool,
    pub avoid: bool,
    pub flat_end_mill: bool,
    pub rest: bool,
    pub pass_start: PassStart,
    pub picks: bool,
    pub corner_relief: &'a CornerRelief,
    /// The top of the job's stock, in the frame of the parameters.
    pub stock_top: Option<f64>,
}

fn refuse(what: &str) -> GenError {
    GenError::Invalid(format!("{V2_POCKET} {what} (turn DEBUGGING V2 PATHS off for the old planner)"))
}

/// The V2 path of one job over `walls`.
pub(super) fn plan(p: &PocketParams, walls: &Region, e: Extras<'_>) -> Result<crate::cl::Toolpath, GenError> {
    if let Some(what) = common_refusal(e.floor_stock, e.tilted, e.yawed, e.sketch, e.boundary, e.avoid, e.flat_end_mill) {
        return Err(refuse(what));
    }
    if e.rest {
        return Err(refuse("does not plan rest machining yet"));
    }
    if e.pass_start != PassStart::Auto {
        return Err(refuse("does not plan a pass start side yet: set it to Auto"));
    }
    if e.picks {
        return Err(refuse("does not plan start or exit picks yet"));
    }
    // Stock over the first level is material that the ladder does not plan:
    // it is never assumed cleared.
    if e.stock_top.is_some_and(|s| s > p.top_z + 1e-6) {
        return Err(refuse("does not plan stock above Top of Part yet: raise Top of Part to the stock top"));
    }
    let mut path = machining2d::pocket_v2(p, walls, e.corner_relief)?;
    path.notes.push(format!(
        "{V2_EXPERIMENTAL} the path kernel planned this 2D Pocket; it can be shown and simulated, and it cannot be posted"
    ));
    Ok(path)
}
