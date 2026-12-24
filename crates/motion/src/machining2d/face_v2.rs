//! Face on the path kernel (#4885): the level ladder, the zigzag rows of the
//! kernel row guide over a box stock, the air entry beside the stock, the
//! plan of each level as kernel steps and the steps as moves
//! (`kernel_emit`). The step is held to the flat of the tool, the plan is
//! complete only when the flat sweeps the whole stock rectangle (read from
//! the stock and the rows, never from the verdict of the guide), and the
//! first row's load is read by the load stage. Each feature that the planner
//! does not honour is refused by name; the old planner is never called.
//! Provenance: our own design record `docs/decisions/4885-v2-face.md`;
//! zigzag rows after Held, On the Computational Geometry of Pocket
//! Machining (1991); the facing practice of public machining handbooks.

use camcraft_pathkernel::entry::{EntryChoice, EntryKind, Heights};
use camcraft_pathkernel::link::LinkTally;
use camcraft_pathkernel::load::{LimitInput, load_limit};
use camcraft_pathkernel::plan::{Cut, Plan};
use camcraft_pathkernel::{ToolShape, Verdict, WorkPlane};

use super::face::{FaceParams, GenError};
use super::face_holes::FaceHoles;
use super::face_stage::levels;
use super::v2_shared::{named, refused};
use crate::cl::Toolpath;
use crate::geo2d::Point2;
use crate::kernel_emit::{EmitFeeds, EmitHeights, LevelPlan, emit_levels};

/// The text that leads each refusal that names a feature.
pub const V2_FACE: &str = "V2 face";

#[path = "face_v2_entry.rs"]
mod entry;
#[path = "face_v2_rows.rs"]
mod rows;
#[path = "face_v2_stock.rs"]
mod stock;
#[cfg(test)]
#[path = "face_v2_tests.rs"]
mod tests;

/// The tool and the stock of one V2 Face, beyond [`FaceParams`]: the box
/// stock footprint `[x0, y0, x1, y1]` in the frame of the rows, the width of
/// the flat that the tool leaves at its tip, and the height of its lead edge
/// when the body has a lead angle (its swept diameter is then wider than the flat).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceV2Job<'a> {
    pub stock: [f64; 4],
    pub flat_width: f64,
    pub lead_height: Option<f64>,
    /// The steel (jaws, fixtures) that stands in the height of the cut, as footprints `[x0, y0, x1, y1]`.
    pub keep_out: &'a [[f64; 4]],
    /// The widest radius (mm) of the cutter, its shank and its holder: the steel is kept this far from the path.
    pub steel_reach: f64,
}

/// The tolerance (mm) of the load reading.
const LOAD_TOL: f64 = 0.001;

fn refuse(what: &str) -> GenError {
    refused(V2_FACE, what)
}

/// Each setting of `p` that V2 does not plan, refused by name. Each field is
/// named, so a new field does not compile until its author decides.
fn supported(p: &FaceParams) -> Result<(), GenError> {
    let FaceParams {
        tool_diameter: _,
        edge_over,
        stepover: _,
        clearance_z: _,
        cut_z: _,
        top_z: _,
        stepdown: _,
        feed: _,
        plunge_feed: _,
        climb: _,
        blend_turns,
        // Inactive while blends are off.
        blend_radius: _,
        holes,
        stock_top,
    } = p;
    if *blend_turns {
        return Err(refuse("does not plan Arc turns at row ends yet"));
    }
    if *holes != FaceHoles::Lift {
        return Err(refuse("does not plan Cut across air or Cut straight through yet: set Holes to Lift over"));
    }
    if edge_over.iter().any(|o| *o != 0.0) {
        return Err(refuse("plans its own overhang at the free edges: the old overhang is not an input"));
    }
    if stock_top.is_none() {
        return Err(refuse("cannot prove the remaining stock top under the complete tool sweep"));
    }
    Ok(())
}

/// The envelope that the recipe plans and proves free of steel, as
/// `[x0, y0, x1, y1]`: the stock rectangle grown across Y to where the disc of
/// the outer rows reaches (the first row hangs over the low edge). The shared
/// gouge law judges the emitted moves against it, so a row that leaves it is
/// still seen. The same inputs as [`face_v2`] give the same numbers.
pub fn face_v2_envelope(p: &FaceParams, job: &FaceV2Job<'_>) -> Result<[f64; 4], GenError> {
    let l = rows::layout(V2_FACE, job.stock, p.tool_diameter, job.flat_width, p.stepover)?;
    let [_, v_lo, _, v_hi] = l.centres();
    let [x0, y0, x1, y1] = job.stock;
    Ok([x0, y0.min(v_lo - l.r), x1, y1.max(v_hi + l.r)])
}

/// The bite of each level: from the material top for the first, then from the level above.
fn bites(p: &FaceParams, zs: &[f64], stock_top: f64) -> Vec<f64> {
    let top = p.top_z.map_or(stock_top, |t| t.max(stock_top));
    let mut above = top;
    zs.iter().map(|z| std::mem::replace(&mut above, *z) - z).collect()
}

/// The V2 path of a Face over the box stock of `job`: for each level the
/// zigzag rows from the low edge, entered from the air beside the stock and
/// joined in the air; the last level is the exact Cut Z. Refused, never
/// cut in part, when anything cannot be proved.
pub fn face_v2(p: &FaceParams, job: &FaceV2Job<'_>) -> Result<Toolpath, GenError> {
    p.validate()?;
    supported(p)?;
    let Some(stock_top) = p.stock_top else { return Err(refuse("cannot prove the remaining stock top under the complete tool sweep")) };
    let layout = rows::layout(V2_FACE, job.stock, p.tool_diameter, job.flat_width, p.stepover)?;
    if let Some(why) = rows::steel_in_reach(&layout, job.keep_out, job.steel_reach) {
        return Err(refuse(&why));
    }
    let zs = levels(p)?;
    if p.clearance_z <= stock_top.max(p.cut_z) {
        return Err(refuse("needs the clearance plane above the stock top"));
    }
    if let Some(lead) = job.lead_height {
        if let Some(b) = bites(p, &zs, stock_top).into_iter().find(|b| *b > lead + 1e-6) {
            return Err(refuse(&format!("cannot cut a level of {b:.3} mm: it is deeper than the lead edge of this face mill ({lead:.3} mm)")));
        }
    }
    let (r, tool_depth) = (layout.r, (stock_top - p.cut_z).max(0.0) + layout.r);
    let tool = named(V2_FACE, ToolShape::disc(r, 0.0, false, tool_depth))?;
    let air = rows::air(V2_FACE, &layout)?;
    let region = rows::region(V2_FACE, &layout, named(V2_FACE, WorkPlane::setup_xy(p.cut_z))?, tool, &air)?;
    let cuts = rows::cuts(V2_FACE, &layout, &region, p.climb)?;
    // The proof of complete: the stock rectangle against the sweep of the flat.
    if let Some(why) = stock::uncovered(&rows::Layout::rows_of(&cuts), job.stock, layout.f) {
        return Err(refuse(&format!("cannot prove that the flat sweeps the whole stock: {why}")));
    }
    let notes = load(&layout, &region, &cuts)?;
    let choice = named(V2_FACE, EntryChoice::new(EntryKind::Air, 0.0, Vec::new()))?;
    let mut tally = LinkTally::default();
    let mut plans: Vec<(Plan, WorkPlane)> = Vec::new();
    for z in &zs {
        crate::cancel::check_inner()?;
        let heights = named(V2_FACE, Heights::new(stock_top - z, p.clearance_z - stock_top, p.clearance_z - z))?;
        let input = entry::LevelInput { lead: V2_FACE, layout: &layout, region: &region, air: &air, heights, choice: &choice, tool };
        plans.push((entry::level_plan(&input, &cuts, &mut tally)?, named(V2_FACE, WorkPlane::setup_xy(*z))?));
    }
    let levels: Vec<LevelPlan<'_>> = plans.iter().map(|(plan, plane)| LevelPlan { plan, plane: *plane }).collect();
    let emit_h = named(V2_FACE, EmitHeights::new(p.clearance_z, stock_top))?;
    let feeds = named(V2_FACE, EmitFeeds::new(p.feed, p.plunge_feed, p.plunge_feed))?;
    let mut path = named(V2_FACE, emit_levels(&levels, emit_h, feeds))?.path;
    path.notes.extend(notes);
    stock::check_moves(V2_FACE, &path, job.stock, stock_top, p.cut_z, layout.r)?;
    Ok(path)
}

/// The load stage on the ordered rows over the solid box, with the first row
/// too: the reading of every row stays within the pitch. The notes of the stage.
fn load(l: &rows::Layout, region: &camcraft_pathkernel::KernelRegion, cuts: &[Cut]) -> Result<Vec<String>, GenError> {
    let reader = stock::BoxStock::new(V2_FACE, l.stock)?;
    let input = named(V2_FACE, LimitInput::new(l.pitch, LOAD_TOL))?;
    let pts: Vec<Vec<Point2>> = cuts.iter().map(|c| c.curve().pts().iter().map(|q| q.at()).collect()).collect();
    match load_limit(region, &reader, &input, &pts) {
        Ok(Verdict::Done { out, fallbacks, notes }) if fallbacks.is_empty() && out.worst <= l.pitch * 1.05 => Ok(notes.iter().map(|n| n.text().to_string()).collect()),
        Ok(_) => Err(refuse("could not read the load of the rows as complete")),
        Err(e) => Err(refuse(&format!("is refused: {}", e.text()))),
    }
}
