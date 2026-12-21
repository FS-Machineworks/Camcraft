//! 2D Pocket (#7786) and 2D Adaptive (#7798) under the V2 path planner: the
//! job's inputs for `machining2d::pocket_v2` and `adaptive_v2`, built from
//! the operation's parameters and the job values that `generate` resolved,
//! each option that the V2 planner does not honour refused by name, and the
//! mark that holds the post.
//! Provenance: our own design records `docs/decisions/7786-v2-pocket.md`
//! and `docs/decisions/7798-v2-adaptive.md`.

use crate::cl::Toolpath;
use crate::geo2d::Region;
use crate::machining2d::{self, AdaptiveMethod, CornerRelief, GenError, PassStart, PocketParams, PocketStrategy, V2_ADAPTIVE, V2_POCKET};
use crate::operation::OpParams;
use crate::operation::material::req_z;
use crate::operation::planner_choice::V2_EXPERIMENTAL;

use super::contour::{Job, common_refusal};

/// The walls and the V2 path of one 2D Pocket or 2D Adaptive job. Each
/// field of the operation is named here: it is read or refused, never
/// dropped. `region` gives the walls; it runs after each refusal of the
/// kind, so that no region control runs for a job that V2 refuses (#7797 review).
pub(in crate::operation::generate) fn plan_job(
    params: &OpParams,
    job: Job,
    region: impl FnOnce() -> Result<Region, GenError>,
) -> Result<(Region, Toolpath), GenError> {
    match params {
        OpParams::Pocket {
            // #7793: the resolved bottom (`job.hl`) leaves it.
            floor_stock: _,
            stepover,
            stock_to_leave,
            clearance_z: _,
            retract_z: _,
            top_z: _,
            bottom_z: _,
            stepdown,
            feed,
            plunge_feed,
            climb,
            strategy,
            entry,
            helix_radius,
            links: _,
            optimal_load,
            blend_turns,
            blend_radius,
            rest,
            corner_relief,
            tilt,
            pass_start,
            picks,
        } => {
            if *strategy == PocketStrategy::Adaptive {
                return Err(GenError::Invalid(crate::operation::POCKET_ADAPTIVE_RETIRED.into()));
            }
            // #7793: the ladder starts at the true stock top where the stock
            // stands over Top of Part; `validate` refuses a clearance or
            // retract plane under that top by name.
            // #7957 audit: the authored window is checked before the raise,
            // as the old planner checks it.
            let top = req_z(job.hl.top, "Top of Part Z")?;
            let bottom = req_z(job.hl.bottom, "Bottom of Part Z")?;
            if top < bottom {
                return Err(GenError::Invalid("cut top below cut bottom".into()));
            }
            let pp = PocketParams {
                links: job.links,
                tool_diameter: job.d,
                stepover: *stepover,
                stock_to_leave: *stock_to_leave,
                clearance_z: job.hl.clearance,
                retract_z: job.hl.retract,
                top_z: job.links.approach.stock_top.map_or(top, |s| s.max(top)),
                bottom_z: bottom,
                stepdown: *stepdown,
                feed: *feed,
                plunge_feed: *plunge_feed,
                climb: *climb,
                strategy: *strategy,
                entry: *entry,
                helix_radius: *helix_radius,
                optimal_load: *optimal_load,
                blend_turns: *blend_turns,
                blend_radius: *blend_radius,
            };
            let extras = Extras {
                // #7793: the resolved bottom (`job.hl`) leaves the floor stock.
                floor_stock: 0.0,
                tilted: tilt.is_some() || job.framed,
                // #7796: a pocket reads no earlier pass, so its walls and its
                // path are in one frame, which `generate` turns back.
                yawed: false,
                sketch: job.sketch,
                boundary: job.boundary,
                avoid: job.avoid,
                flat_end_mill: job.flat_end_mill,
                rest: rest.is_some(),
                pass_start: *pass_start,
                picks: *picks != Default::default(),
                corner_relief,
                stock_top: job.links.approach.stock_top,
            };
            check(V2_POCKET, pp.top_z, &extras)?;
            let walls = region()?;
            let path = plan(&pp, &walls, &extras)?;
            Ok((walls, path))
        }
        // The `troch` controls belong to the Trochoidal method, which V2
        // refuses; `stepover` is not read by 2D Adaptive on either planner.
        OpParams::Adaptive2D {
            stepover,
            stock_to_leave,
            clearance_z: _,
            retract_z: _,
            top_z: _,
            bottom_z: _,
            stepdown,
            feed,
            plunge_feed,
            climb,
            entry,
            helix_radius,
            links: _,
            optimal_load,
            method,
            troch: _,
            blend_turns,
            blend_radius,
            rest,
            corner_relief,
            tilt,
            pass_start,
            picks,
        } => {
            let pp = PocketParams {
                links: job.links,
                tool_diameter: job.d,
                stepover: *stepover,
                stock_to_leave: *stock_to_leave,
                clearance_z: job.hl.clearance,
                retract_z: job.hl.retract,
                top_z: req_z(job.hl.top, "Top of Part Z")?,
                bottom_z: req_z(job.hl.bottom, "Bottom of Part Z")?,
                stepdown: *stepdown,
                feed: *feed,
                plunge_feed: *plunge_feed,
                climb: *climb,
                strategy: PocketStrategy::Adaptive,
                entry: *entry,
                helix_radius: *helix_radius,
                optimal_load: *optimal_load,
                blend_turns: *blend_turns,
                blend_radius: *blend_radius,
            };
            let extras = Extras {
                floor_stock: 0.0,
                tilted: tilt.is_some() || job.framed,
                yawed: job.yawed,
                sketch: job.sketch,
                boundary: job.boundary,
                avoid: job.avoid,
                flat_end_mill: job.flat_end_mill,
                rest: rest.is_some(),
                pass_start: *pass_start,
                picks: *picks != Default::default(),
                corner_relief,
                stock_top: job.links.approach.stock_top,
            };
            check(V2_ADAPTIVE, pp.top_z, &extras)?;
            let walls = region()?;
            let path = plan_adaptive(&pp, *method, &walls, &extras)?;
            Ok((walls, path))
        }
        _ => Err(GenError::Invalid("the V2 2D Pocket and 2D Adaptive planner was called for a different operation kind".to_string())),
    }
}

/// The options of the operation that live outside [`PocketParams`].
struct Extras<'a> {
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
fn held(mut path: Toolpath, kind: &str) -> Toolpath {
    path.notes.push(format!("{V2_EXPERIMENTAL} the path kernel planned this {kind}; it can be shown and simulated, and it cannot be posted"));
    path
}

fn check(lead: &str, top_z: f64, e: &Extras<'_>) -> Result<(), GenError> {
    match job_refusal(top_z, e) {
        Some(what) => Err(GenError::Invalid(format!("{lead} {what} (turn DEBUGGING V2 PATHS off for the old planner)"))),
        None => Ok(()),
    }
}

/// The V2 path of one 2D Pocket job over `walls`, after [`check`].
fn plan(p: &PocketParams, walls: &Region, e: &Extras<'_>) -> Result<Toolpath, GenError> {
    Ok(held(machining2d::pocket_v2(p, walls, e.corner_relief)?, "2D Pocket"))
}

/// The V2 path of one 2D Adaptive job over `walls`, by its `method`, after [`check`].
fn plan_adaptive(p: &PocketParams, method: AdaptiveMethod, walls: &Region, e: &Extras<'_>) -> Result<Toolpath, GenError> {
    Ok(held(machining2d::adaptive_v2(p, method, walls, e.corner_relief)?, "2D Adaptive"))
}
