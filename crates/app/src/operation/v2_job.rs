//! The inputs of each V2 path planner kind (2D Contour #7774, 2D Pocket
//! #7786, 2D Adaptive #7798), built from the operation's parameters and the
//! job values that `generate` resolved, so that the generation match keeps
//! one short arm for each kind (**400-line files**).
//! Provenance: our own design records `docs/decisions/7774-v2-contour.md`,
//! `docs/decisions/7786-v2-pocket.md` and `docs/decisions/7798-v2-adaptive.md`.

use crate::cl::Toolpath;
use crate::geo2d::Region;
use crate::links::Links;
use crate::machining2d::{ContourParams, GenError, PocketParams, PocketStrategy, WallPass};

use super::OpParams;
use super::heights::ResolvedHeights;
use super::material::req_z;
use super::selection::SelectionGeometry;

/// The job values that each V2 kind reads, resolved once in `generate`.
pub(super) struct Job {
    /// The tool diameter.
    pub d: f64,
    pub hl: ResolvedHeights,
    pub links: Links,
    /// A 3+2 frame is set for the job.
    pub framed: bool,
    pub yawed: bool,
    pub sketch: bool,
    pub boundary: bool,
    pub avoid: bool,
    pub flat_end_mill: bool,
}

fn not_this_kind(kind: &str) -> GenError {
    GenError::Invalid(format!("the V2 {kind} planner was called for a different operation kind"))
}

/// The walls and the V2 path of one 2D Contour job. `selection` and `passes`
/// are the picked walls and the wall passes that `generate` resolved.
pub(super) fn contour(
    params: &OpParams,
    job: &Job,
    selection: Option<Result<SelectionGeometry, GenError>>,
    passes: &[WallPass],
) -> Result<(Region, Toolpath), GenError> {
    let OpParams::Contour {
        floor_stock,
        stock_to_leave,
        stepdown,
        feed,
        plunge_feed,
        climb,
        side,
        lead,
        tolerance,
        tab_count,
        tab_width,
        tab_height,
        entry,
        helix_radius,
        blend_turns,
        blend_radius,
        picks,
        finish,
        finish_feed,
        tilt,
        chain_overrides,
        ..
    } = params
    else {
        return Err(not_this_kind("2D Contour"));
    };
    let cp = ContourParams {
        tool_diameter: job.d,
        stock_to_leave: *stock_to_leave,
        clearance_z: job.hl.clearance,
        retract_z: req_z(job.hl.retract, "Retract Z")?,
        top_z: req_z(job.hl.top, "Top of Part Z")?,
        bottom_z: req_z(job.hl.bottom, "Bottom of Part Z")?,
        stepdown: *stepdown,
        feed: *feed,
        plunge_feed: *plunge_feed,
        climb: *climb,
        side: *side,
        lead: *lead,
        tolerance: *tolerance,
        tab_count: *tab_count,
        tab_width: *tab_width,
        tab_height: *tab_height,
        entry: *entry,
        helix_radius: *helix_radius,
        blend_turns: *blend_turns,
        blend_radius: *blend_radius,
        links: job.links,
        picks: picks.clone(),
        stock_footprint: None,
    };
    let extras = super::v2_contour::Extras {
        floor_stock: *floor_stock,
        tilted: tilt.is_some() || job.framed,
        yawed: job.yawed,
        finish: finish.is_some() || finish_feed.is_some(),
        chain_overrides: chain_overrides.len(),
        sketch: job.sketch,
        boundary: job.boundary,
        avoid: job.avoid,
        flat_end_mill: job.flat_end_mill,
        selection,
        passes,
    };
    super::v2_contour::plan(cp, extras)
}

/// The V2 path of one 2D Pocket or 2D Adaptive job over `walls`. Each field
/// of the operation is named here: it is read or refused, never dropped.
pub(super) fn pocket(params: &OpParams, job: &Job, walls: &Region) -> Result<Toolpath, GenError> {
    match params {
        OpParams::Pocket {
            floor_stock,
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
                strategy: *strategy,
                entry: *entry,
                helix_radius: *helix_radius,
                optimal_load: *optimal_load,
                blend_turns: *blend_turns,
                blend_radius: *blend_radius,
            };
            let extras = super::v2_pocket::Extras {
                floor_stock: *floor_stock,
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
            super::v2_pocket::plan(&pp, walls, extras)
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
            let extras = super::v2_pocket::Extras {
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
            super::v2_pocket::plan_adaptive(&pp, *method, walls, extras)
        }
        _ => Err(not_this_kind("2D Pocket or 2D Adaptive")),
    }
}
