//! 2D Pocket (#7786) and 2D Adaptive (#7798) under the V2 path planner: the
//! job's inputs for `machining2d::pocket_v2` and `adaptive_v2`, each option that the V2 planner does not
//! honour refused by name, and the mark that holds the post.
//! Provenance: our own design record `docs/decisions/7786-v2-pocket.md`.

use crate::geo2d::Region;
use crate::machining2d::{self, AdaptiveMethod, CornerRelief, GenError, PassStart, PocketParams, V2_ADAPTIVE, V2_POCKET};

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

/// The text of the first job option that neither kind honours.
fn job_refusal(top_z: f64, e: &Extras<'_>) -> Option<&'static str> {
    if let Some(what) = common_refusal(e.floor_stock, e.tilted, e.yawed, e.sketch, e.boundary, e.avoid, e.flat_end_mill) {
        return Some(what);
    }
    if e.rest {
        return Some("does not plan rest machining yet");
    }
    if e.pass_start != PassStart::Auto {
        return Some("does not plan a pass start side yet: set it to Auto");
    }
    if e.picks {
        return Some("does not plan start or exit picks yet");
    }
    // Stock over the first level is material that the ladder does not plan:
    // it is never assumed cleared.
    if e.stock_top.is_some_and(|s| s > top_z + 1e-6) {
        return Some("does not plan stock above Top of Part yet: raise Top of Part to the stock top");
    }
    None
}

/// `path` with the note that holds its post.
fn held(mut path: crate::cl::Toolpath, kind: &str) -> crate::cl::Toolpath {
    path.notes.push(format!("{V2_EXPERIMENTAL} the path kernel planned this {kind}; it can be shown and simulated, and it cannot be posted"));
    path
}

fn check(lead: &str, top_z: f64, e: &Extras<'_>) -> Result<(), GenError> {
    match job_refusal(top_z, e) {
        Some(what) => Err(GenError::Invalid(format!("{lead} {what} (turn DEBUGGING V2 PATHS off for the old planner)"))),
        None => Ok(()),
    }
}

/// The V2 path of one 2D Pocket job over `walls`.
pub(super) fn plan(p: &PocketParams, walls: &Region, e: Extras<'_>) -> Result<crate::cl::Toolpath, GenError> {
    check(V2_POCKET, p.top_z, &e)?;
    Ok(held(machining2d::pocket_v2(p, walls, e.corner_relief)?, "2D Pocket"))
}

/// The V2 path of one 2D Adaptive job over `walls`, by its `method`.
pub(super) fn plan_adaptive(p: &PocketParams, method: AdaptiveMethod, walls: &Region, e: Extras<'_>) -> Result<crate::cl::Toolpath, GenError> {
    check(V2_ADAPTIVE, p.top_z, &e)?;
    Ok(held(machining2d::adaptive_v2(p, method, walls, e.corner_relief)?, "2D Adaptive"))
}
