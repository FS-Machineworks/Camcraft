//! Workholding in a carried setup (#321): a setup entered with the body
//! the earlier setups machined (#317) holds THAT body, not its declared
//! block - so its fixtures are read against the carried stock. A fixture
//! standing inside the material the program really carries in (a vise
//! jaw modelled into a wall setup 1 left standing, a clamp on a face that
//! is still there) is workholding that cannot be where it is modelled:
//! every fixture verdict of that setup judged steel the machine will not
//! hold there, and the post is refused by name.
//!
//! Provenance: our own design per #308's research decision (the carried
//! body is the incoming stock, read through each setup's transform);
//! plain re-clamp practice from machine-tool handbooks. No vendor
//! material consulted.
//!
//! ## The laws here
//!
//! - **The carried body, not the declared block.** Only the body the
//!   setup is ENTERED with is read (`rest::entered_body`, the carried-body
//!   cache's entry): a clamp seated in a pocket setup 1 cut, inside the
//!   declared block but clear of the real material, is no conflict.
//! - **Penetration, not contact.** A column counts when its centre lies
//!   strictly inside the fixture's footprint and its material
//!   (`floor..top`) overlaps the fixture's steel by more than the
//!   contact tolerance - jaws gripping a side face and a part seated on
//!   a plate or in a nest are contact by design. When continuous stock
//!   history is absent, a footprint narrower than a cell is judged by
//!   the column under its own centre.
//! - **The shape, not the box (#1530, #1580).** The box is the broad
//!   phase; a fixture it flags is then judged by its closed world mesh,
//!   in two readings plus sub-pitch boundary subdivision:
//!   - **On each column** whose centre the box holds: the steel on the
//!     column's vertical line (and on four lines [`CARRIED_CONTACT_TOL`]
//!     beside it - a face at the column centre is contact) against the
//!     column's material.
//!   - **Between the columns**: every rectangle spanned by four
//!     neighbouring material columns (trimmed by the tolerance) is read
//!     WHOLE against the material all four agree on
//!     (`FixtureMesh::steel_in_prism`) - a post or a lip narrower than
//!     the pitch standing in the part cannot pass between the lines.
//!   - **At side faces and steps (#1580)**: where continuous stock
//!     history is retained, boundary tiles where corners disagree or
//!     material meets air are subdivided against the continuous stock
//!     and fixture mesh down to sub-pitch tolerances.
//!
//!   A vise is its jaws, not the box that spans the part they grip; a
//!   nest is its walls and floor. The mesh only acquits: an open,
//!   refused or coarse-fidelity mesh, a line or rectangle it cannot read
//!   (budget spent, inconsistent winding), keeps the box verdict. A
//!   recorded mesh error of at most [`MESH_JUDGE_MAX_CHORD`] (#8432)
//!   lets the real faces judge on a stock with continuous history; a
//!   larger error, an unknown one, or a stock without history (#8467's
//!   review: the boundary scan returns at once there, and a side wall
//!   the column lines cannot see is not read) keeps the box, and the
//!   refusal says what was judged and what helps. The error never
//!   widens the sideways contact allowance: the audit of #8432 showed a
//!   widened allowance let a lip up to twice the tolerance wide slip
//!   between the column lines.
//! - **Live, like every workholding law.** Read at the post gate against
//!   the steel as it stands now, never baked into a stamp (`fixture`'s
//!   live-gate law). The machine table is not read: the table is what the
//!   setup's stock stands on, not steel placed against it.
//! - **Bounded, never "clear" by exhaustion (#7147).** The boundary scans
//!   of all carried fixtures of one gate run share one work budget
//!   ([`SCAN_WORK_BUDGET`]). A fixture whose scan did not finish is a
//!   "could not judge" problem with the numbers - it holds the post.
//! - **Unreadable is not clear.** A carry the gate cannot read leaves the
//!   ops of that setup refused by their own generation (#318/#319); this
//!   clause adds nothing for it, it never reads the declared block instead.

use flecs_ecs::prelude::{Entity, World};

use crate::fixture::{FIXTURE_HIT_TOL, FixtureBox};
use crate::geo2d::Point2;
use crate::model;
use crate::stock_sim::{Body, SCAN_WORK_BUDGET, ScanWork, boundary_box_penetration, boundary_box_penetration_within};
use camcraft_sim::fixture_mesh::FixtureMesh;

pub use crate::fixture_carried_mesh::{mesh_penetration, MESH_VISIT_BUDGET};
pub(crate) use crate::fixture_carried_mesh::mesh_penetration_within;

/// The phrase every carried-workholding refusal carries.
pub const FIXTURE_IN_CARRIED: &str = "stands inside the stock carried from";

/// The phrase of a carried hold the gate could not finish judging (#7147).
pub const FIXTURE_HOLD_NOT_JUDGED: &str = "could not be judged against the stock carried from";

/// How far a fixture's MESH may reach into the carried material and
/// still be contact, in millimetres (#1530): a jaw face on a side face,
/// a part seated on a nest floor. Ten microns - below any fit a jaw or
/// nest is modelled to, above the float dust of a carried body.
pub const CARRIED_CONTACT_TOL: f64 = 0.01;

/// The largest recorded mesh error (#8432) a fixture's real faces are
/// still judged with: at or below it the mesh judgement reads, above it
/// or unknown the box verdict stands. The error only chooses the judge;
/// every line of the mesh judgement keeps [`CARRIED_CONTACT_TOL`].
pub const MESH_JUDGE_MAX_CHORD: f64 = 0.1;

/// The stable kind name of the mesh-judged warning (#8467): the gate
/// report's warning and the post's warning channel both read it. A change
/// of this name is a change of the MCP answer.
pub const MESH_JUDGED_KIND: &str = "fixture_mesh_judged";

/// The cell index span `lo..hi` covers (one cell of slack each side),
/// clamped to the grid: float -> index through a clamp, never an
/// unchecked cast.
pub(crate) fn cell_span(lo: f64, hi: f64, o: f64, cell: f64, n: usize) -> (usize, usize) {
    let top = n as f64;
    let i0 = ((lo - o) / cell - 1.0).floor().clamp(0.0, top);
    let i1 = ((hi - o) / cell + 1.0).ceil().clamp(0.0, top);
    (i0 as usize, i1 as usize)
}

/// `b`'s footprint, ordered, when every bound of it is finite.
pub(crate) fn footprint(b: &FixtureBox) -> Option<(f64, f64, f64, f64)> {
    let (bx0, bx1) = (b.min.x.min(b.max.x), b.max.x.max(b.min.x));
    let (by0, by1) = (b.min.y.min(b.max.y), b.max.y.max(b.min.y));
    let all = [bx0, bx1, by0, by1, b.min.z, b.max.z];
    all.iter().all(|v| v.is_finite()).then_some((bx0, bx1, by0, by1))
}

/// Walk the columns `b`'s footprint holds (centre strictly inside), and
/// the column under the footprint's centre when it holds none, taking
/// the worst depth `judge(k, centre, inside, worst so far)` reports.
pub(crate) fn scan(
    body: &Body,
    b: &FixtureBox,
    mut judge: impl FnMut(usize, Point2, bool, Option<f64>) -> Option<f64>,
) -> Option<f64> {
    let dex = &body.dex;
    let (bx0, bx1, by0, by1) = footprint(b)?;
    if !(dex.cell.is_finite() && dex.cell > 0.0) {
        return None;
    }
    let (ix0, ix1) = cell_span(bx0, bx1, dex.x0, dex.cell, dex.nx);
    let (iy0, iy1) = cell_span(by0, by1, dex.y0, dex.cell, dex.ny);
    let mut worst: Option<f64> = None;
    let mut any_inside = false;
    let take = |worst: &mut Option<f64>, d: Option<f64>| {
        if let Some(d) = d {
            *worst = Some(worst.map_or(d, |w: f64| w.max(d)));
        }
    };
    for iy in iy0..iy1 {
        for ix in ix0..ix1 {
            let c = dex.center(ix, iy);
            let inside = c.x > bx0 + FIXTURE_HIT_TOL
                && c.x < bx1 - FIXTURE_HIT_TOL
                && c.y > by0 + FIXTURE_HIT_TOL
                && c.y < by1 - FIXTURE_HIT_TOL;
            if inside {
                any_inside = true;
                let k = ix + iy * dex.nx;
                if !body.empty_at(k) {
                    let d = judge(k, c, true, worst);
                    take(&mut worst, d);
                }
            }
        }
    }
    // A footprint narrower than a cell holds no column centre: the column
    // under its own centre speaks for it, never nothing.
    let mid = Point2::new((bx0 + bx1) * 0.5, (by0 + by1) * 0.5);
    if !any_inside && !body.has_continuous_history() && let Some(k) = dex.col(mid) && !body.empty_at(k) {
        let d = judge(k, mid, false, worst);
        take(&mut worst, d);
    }
    worst
}

/// Column `k`'s material overlap with the box's Z span.
pub(crate) fn box_depth(body: &Body, b: &FixtureBox, k: usize) -> f64 {
    let (bz0, bz1) = (b.min.z.min(b.max.z), b.max.z.max(b.min.z));
    overlap(&material(body, k), bz0, bz1)
}

/// An unread exact ray keeps the conservative column hull.
pub(crate) fn material(body: &Body, k: usize) -> Vec<(f64, f64)> {
    if body.needs_continuous_column(k) {
        let c = body.dex.center(k % body.dex.nx, k / body.dex.nx);
        if let Ok(spans) = body.continuous_spans_at(c.x, c.y) {
            return spans;
        }
    }
    body.material_spans_at(k).unwrap_or_else(|_| vec![(body.floor_at(k), body.dex.top_at(k))])
}

/// How deep `b` stands in `body`'s material: the largest Z overlap of a
/// column whose centre lies strictly inside the box's footprint, or
/// `None` when no column overlaps beyond [`FIXTURE_HIT_TOL`].
#[must_use]
pub fn penetration(body: &Body, b: &FixtureBox) -> Option<f64> {
    boundary_box_penetration(body, b, box_columns(body, b))
}

/// [`penetration`] paid from `work` (#7147): a spent `work` is no verdict.
fn penetration_within(body: &Body, b: &FixtureBox, work: &mut ScanWork) -> Option<f64> {
    boundary_box_penetration_within(body, b, box_columns(body, b), work)
}

fn box_columns(body: &Body, b: &FixtureBox) -> Option<f64> {
    scan(body, b, |k, _, _, _| Some(box_depth(body, b, k)).filter(|d| d.is_finite() && *d > FIXTURE_HIT_TOL))
}

/// Material `lo..hi` overlapped by `spans`, in millimetres.
pub(crate) fn overlap(spans: &[(f64, f64)], lo: f64, hi: f64) -> f64 {
    spans.iter().map(|&(a, b)| (b.min(hi) - a.max(lo)).max(0.0)).sum()
}

/// One fixture's verdict in `body`: the depth it stands, and whether its
/// real faces judged it (#8432, #8467).
struct FixtureJudge {
    /// The depth the verdict reads: the box flags, the mesh judges what
    /// it flagged (#1530). `None` is no verdict of penetration.
    depth: Option<f64>,
    /// True when the mesh ran to its end and judged: the real faces
    /// chose the verdict, not the box round them (#8467).
    mesh_judged: bool,
}

/// One fixture's depth in `body`: the box flags, the mesh judges what it
/// flagged (#1530). A recorded mesh error of at most
/// [`MESH_JUDGE_MAX_CHORD`] (#8432) lets the real faces judge on a stock
/// with continuous history; a larger error, an unknown one, a stock
/// without history (#8467's review: the boundary scan returns at once
/// there and a side wall the column lines cannot see is not read), a
/// coarse-fidelity fixture (#864) or a mesh that refuses keeps the box
/// verdict, logged. The error only chooses the judge: it never widens
/// the sideways allowance (the audit of #8432 - a widened allowance let
/// a lip up to twice the tolerance wide slip between the column lines).
fn fixture_judge(world: &World, fname: &str, fe: &Entity, body: &Body, work: &mut ScanWork) -> FixtureJudge {
    let none = FixtureJudge { depth: None, mesh_judged: false };
    let Some(a) = model::entity_world_aabb(world, fe) else { return none };
    let b = FixtureBox { min: a.min, max: a.max };
    let Some(boxed) = penetration_within(body, &b, work) else { return none };
    // #8432: a recorded mesh error above the limit, or an unknown one,
    // is a mesh we do not judge: the box verdict stands. #8467's review:
    // on a stock without continuous history no recorded error is judged
    // by the mesh either - a side wall between the column lines is not
    // seen there.
    if crate::model_fidelity::chord_of(world, fe)
        .is_some_and(|c| crate::model_fidelity::is_unknown(c) || c > MESH_JUDGE_MAX_CHORD || !body.has_continuous_history())
    {
        return FixtureJudge { depth: Some(boxed), mesh_judged: false };
    }
    let Some(tris) = model::world_facets(world, fe) else { return FixtureJudge { depth: Some(boxed), mesh_judged: false } };
    match FixtureMesh::build(&tris) {
        Ok(mesh) => {
            let mut budget = MESH_VISIT_BUDGET;
            let d = mesh_penetration_within(body, &b, &mesh, &mut budget, work);
            if budget == 0 {
                tracing::info!(fixture = %fname, "carried-stock hold partly judged by the bounding box: the mesh visit budget ran out");
            }
            // A spent visit budget is a partial box judgement, never a
            // mesh one: the warning of #8467 does not ride it.
            FixtureJudge { depth: d, mesh_judged: budget > 0 }
        }
        Err(why) => {
            tracing::info!(fixture = %fname, "carried-stock hold judged by the bounding box: {why}");
            FixtureJudge { depth: Some(boxed), mesh_judged: false }
        }
    }
}

/// #8467: one carried fixture whose real faces judged the verdict the
/// post accepted, and the recorded mesh error that chose the judge.
/// `op` is the setup's first operation in program order, `setup` the
/// setup that carries the stock, `text` the warning line.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshJudged {
    pub op: String,
    pub setup: String,
    pub text: String,
}

/// The gate's carried-workholding clause from one scan: the refusals
/// and the #8467 mesh-judged warnings together, so one post pays one
/// history read for both.
#[derive(Debug, Default)]
pub struct CarriedVerdicts {
    pub problems: Vec<String>,
    pub mesh_judged: Vec<MeshJudged>,
}

/// The gate's carried-workholding clause: per setup entered with a
/// carried body, one problem per tagged fixture standing in it. The
/// setup's first op in program order reads the chain (every op of a
/// setup is entered with the same body).
#[must_use]
pub fn carried_fixture_problems(world: &World) -> Vec<String> {
    carried_fixture_verdicts(world).problems
}

/// [`carried_fixture_problems`] paid from `work`: one budget for every
/// carried fixture of the program (#7147). A fixture judged after `work`
/// is spent is a "could not judge" problem, never a pass.
#[must_use]
pub fn carried_fixture_problems_with(world: &World, work: ScanWork) -> Vec<String> {
    carried_fixture_verdicts_with(world, work).problems
}

/// [`carried_fixture_problems`] and the #8467 warnings of one scan: a
/// fixture the real faces judged and the post accepted rides
/// `mesh_judged`, named with its recorded mesh error.
#[must_use]
pub fn carried_fixture_verdicts(world: &World) -> CarriedVerdicts {
    carried_fixture_verdicts_with(world, ScanWork::new(SCAN_WORK_BUDGET))
}

/// [`carried_fixture_problems_with`] and the #8467 warnings of one scan,
/// paid from `work`: one budget for every carried fixture of the program
/// (#7147).
#[must_use]
pub fn carried_fixture_verdicts_with(world: &World, mut work: ScanWork) -> CarriedVerdicts {
    let mut problems = Vec::new();
    let mut mesh_judged = Vec::new();
    let mut seen: Vec<Option<String>> = Vec::new();
    for (name, e) in crate::setup::operation_order(world) {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let setup = crate::setup::effective(world, op.setup.as_deref());
        if seen.contains(&setup) {
            continue;
        }
        seen.push(setup.clone());
        let fixtures = crate::fixture::tagged(world, setup.as_deref());
        if fixtures.is_empty() {
            continue;
        }
        let tool_r = model::find_by_name(world, &op.tool)
            .and_then(|t| model::tool_of(world, &t))
            .map_or(0.0, |t| t.diameter * 0.5);
        // A refused carry is refused by every op's own generation.
        let Ok(Some((origin, body))) = crate::rest::entered_body(world, &name, setup.as_deref(), tool_r) else {
            continue;
        };
        let to = setup.as_deref().unwrap_or_default();
        for (fname, fe) in fixtures {
            let judge = fixture_judge(world, &fname, &fe, &body, &mut work);
            if work.spent() {
                problems.push(format!(
                    "setup '{to}': fixture '{fname}' {FIXTURE_HOLD_NOT_JUDGED} setup '{origin}': the hold check spent its \
                     work budget ({} of {} history reads, {} regions) - the post is held; re-check the hold, or simplify \
                     the fixture mesh or the program",
                    work.used(),
                    work.total(),
                    work.regions()
                ));
            } else if let Some(d) = judge.depth {
                // #8432: when the box was judged for a fidelity reason, the
                // refusal says what was judged and what brings the mesh in.
                // #8467's review: the advice follows the recorded cause
                // (#4670, #6546), the error shows three decimals, and a
                // stock without history names its own reason.
                let why = match crate::model_fidelity::chord_of(world, &fe) {
                    Some(c) if crate::model_fidelity::is_unknown(c) => {
                        String::from("; the box was judged: nobody knows how exact its mesh is - re-import the model to verify it")
                    }
                    Some(c) if c > MESH_JUDGE_MAX_CHORD => {
                        format!("; the box was judged: its mesh error of {c:.3} mm is past the {MESH_JUDGE_MAX_CHORD} mm the real faces are judged with - {}", crate::model_fidelity::advice_with_tolerance(crate::model_fidelity::cause_of(world, &fe), crate::model_fidelity::file_tolerance_of(world, &fe)))
                    }
                    Some(_) if !body.has_continuous_history() => {
                        String::from("; the box was judged: the carried stock has no continuous history, so the real faces are not read against it - a side wall between the column lines would not be seen; the recorded error keeps the box, and a stock with history judges the real faces")
                    }
                    _ => String::new(),
                };
                problems.push(format!(
                    "setup '{to}': fixture '{fname}' {FIXTURE_IN_CARRIED} setup '{origin}' ({d:.2} mm deep) - \
                     the part that setup leaves cannot be held as modelled; move the fixture or re-check the hold{why}"
                ));
            } else if judge.mesh_judged && let Some(c) = crate::model_fidelity::chord_of(world, &fe) {
                // #8467: the real faces judged the fixture and the post
                // accepts it. The warning names the recorded mesh error:
                // real steel can stand in the part by up to about that
                // error, because the judgement reads the mesh, not the
                // true surface. An unrecorded error (the default fidelity)
                // names nothing and warns nothing.
                if !crate::model_fidelity::is_unknown(c) {
                    mesh_judged.push(MeshJudged {
                        op: name.clone(),
                        setup: to.to_string(),
                        text: format!(
                            "setup '{to}': fixture '{fname}' was judged by its real faces against the stock carried \
                             from setup '{origin}'; the recorded mesh error is {c:.3} mm, so real steel can stand in \
                             the part by up to about that error"
                        ),
                    });
                }
            }
        }
    }
    CarriedVerdicts { problems, mesh_judged }
}
