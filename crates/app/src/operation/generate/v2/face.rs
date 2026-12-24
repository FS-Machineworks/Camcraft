//! Face under the V2 path planner (#4885): the job's inputs for
//! `machining2d::face_v2`, built from the operation's parameters and the job
//! values that `generate` resolved, each option that the V2 planner does not
//! honour refused by name, and the mark that holds the post.
//! Provenance: our own design record `docs/decisions/4885-v2-face.md`.

use crate::cl::Toolpath;
use crate::geo2d::{Loop, Point2, Region};
use crate::machining2d::{self, FaceParams, FaceV2Job, GenError, V2_FACE};
use crate::operation::OpParams;
use crate::operation::heights::ResolvedHeights;
use crate::operation::material::req_z;
use crate::operation::planner_choice::V2_EXPERIMENTAL;
use crate::tools::{Tool, ToolKind};

/// The job values that the V2 Face reads, resolved once in `generate`.
pub(in crate::operation::generate) struct Job<'a> {
    pub d: f64,
    pub hl: ResolvedHeights,
    /// The stock top in the frame of the rows, when it is known.
    pub stock_top: Option<f64>,
    pub tool: &'a Tool,
    pub framed: bool,
    pub yawed: bool,
    pub sketch: bool,
    pub boundary: bool,
    pub avoid: bool,
    /// The source is the setup's Stock.
    pub from_stock: bool,
    pub stock: StockFacts,
    /// An earlier operation of the setup cuts the stock (or the stock is in doubt).
    pub ahead: bool,
    /// The steel (tagged fixtures) and the parts beside the stock, as boxes `[x0, y0, z0, x1, y1, z1]`.
    pub steel: Vec<[f64; 6]>,
    /// The widest radius of the cutter, its shank and its holder.
    pub steel_reach: f64,
}

/// What `generate` knows of the stock, as it read it.
#[derive(Clone, Copy, Debug)]
pub(in crate::operation::generate) struct StockFacts {
    /// A box or a cylinder, not a mesh that was sampled.
    pub analytic: bool,
    pub fidelity_known: bool,
    /// Stock carried from an earlier setup.
    pub carried: bool,
    /// The footprint of the stock box in the frame of the rows, when it is read.
    pub aabb_xy: Option<[f64; 4]>,
}

fn refuse(what: &str) -> GenError {
    GenError::Invalid(format!("{V2_FACE} {what} (turn DEBUGGING V2 PATHS off for the old planner)"))
}

/// The rectangle `[x0, y0, x1, y1]` that `region` is, or `None`: one outline
/// that fills its bounding box.
fn rectangle(region: &Region) -> Option<[f64; 4]> {
    let (lo, hi) = region.bounds()?;
    let fills = region.loops().len() == 1 && (region.area() - (hi.x - lo.x) * (hi.y - lo.y)).abs() <= 1e-6 * (1.0 + region.area().abs());
    fills.then_some([lo.x, lo.y, hi.x, hi.y])
}

/// Each setting or job value that V2 does not plan, refused by name.
fn check(params: &OpParams, j: &Job<'_>) -> Result<(), GenError> {
    let OpParams::Face { tilt, picks, .. } = params else {
        return Err(GenError::Invalid("the V2 Face planner was called for a different operation kind".to_string()));
    };
    let refusals = [
        (tilt.is_some() || j.framed, "does not plan a tilted 3+2 setup yet"),
        (j.yawed, "does not plan a rotated WCS yet"),
        (j.sketch, "does not plan a DXF sketch source yet"),
        (!j.from_stock, "does not plan a picked face, a picked chain or a model outline yet: use Stock as the source"),
        (j.boundary, "does not plan Boundary settings (an open boundary or a turned band too) yet"),
        (j.avoid, "does not plan to route around 'Do not touch' items yet"),
        (!picks.path.is_empty(), "does not plan a start point or an exit point yet"),
        (!matches!(j.tool.kind, ToolKind::EndMill | ToolKind::BullNose) || j.tool.face_width() <= 0.0, "needs a supported flat end mill or face mill with a known flat cutting width"),
        (j.stock.carried, "cannot prove the stock that an earlier setup carried yet"),
        (!j.stock.analytic || !j.stock.fidelity_known, "cannot prove the stock surface of a stock made from a model yet"),
        (j.ahead, "cannot prove the remaining stock top under the complete tool sweep: an earlier operation cuts this stock"),
        (j.stock_top.is_none(), "cannot prove the remaining stock top under the complete tool sweep"),
    ];
    match refusals.into_iter().find(|(yes, _)| *yes) {
        Some((_, what)) => Err(refuse(what)),
        None => Ok(()),
    }
}

/// The stock rectangle of the job from its footprint `region`, or the refusal
/// of round bar stock and of each stock that is not the plain box.
fn box_of(region: &Region, j: &Job<'_>) -> Result<[f64; 4], GenError> {
    let Some(rect) = rectangle(region) else {
        return Err(refuse("needs rectangular box stock: round bar stock and other shapes are not planned yet"));
    };
    if let Some(a) = j.stock.aabb_xy {
        if a.iter().zip(&rect).any(|(p, q)| (p - q).abs() > 1e-4) {
            return Err(refuse("cannot prove that the stock is the plain box that its footprint shows"));
        }
    }
    Ok(rect)
}

/// The footprint of the job as the shared gouge law reads it: the stock
/// rectangle grown across Y to the envelope that the recipe PLANNED and proved
/// free (`face_v2_envelope`: the centre area of the rows and the air beside
/// it; `face_v2` refuses by name when steel, a fixture or a part is within the
/// reach of the cutter, its shank or its holder). V2 hangs the outer rows over
/// the stock edge so that no row takes the whole cutter, so that edge is open
/// there. The law then judges the emitted moves against the plan, not against
/// themselves: a row that leaves the envelope is still seen. A part, a jaw or a
/// protected item is judged by its own laws, which this does not touch.
fn open_rim(envelope: [f64; 4]) -> Result<Region, GenError> {
    let [x0, y0, x1, y1] = envelope;
    let ring = vec![Point2::new(x0, y0), Point2::new(x1, y0), Point2::new(x1, y1), Point2::new(x0, y1)];
    Loop::new(ring).and_then(|l| Region::new(vec![l])).map_err(|e| GenError::Invalid(format!("{V2_FACE} cannot read the open edge of the stock ({e})")))
}

/// The footprint and the V2 path of one Face job. `region` gives the stock
/// footprint; it runs after each refusal of the kind.
pub(in crate::operation::generate) fn plan_job(
    params: &OpParams,
    job: Job<'_>,
    region: impl FnOnce() -> Result<Region, GenError>,
) -> Result<(Region, Toolpath), GenError> {
    check(params, &job)?;
    let OpParams::Face { stepover, stepdown, feed, plunge_feed, climb, blend_turns, blend_radius, holes, .. } = params else {
        return Err(GenError::Invalid("the V2 Face planner was called for a different operation kind".to_string()));
    };
    let footprint = region()?;
    let rect = box_of(&footprint, &job)?;
    let cut_z = req_z(job.hl.bottom, "Cut Z")?;
    let fp = FaceParams {
        tool_diameter: job.d,
        edge_over: [0.0; 2],
        stepover: *stepover,
        clearance_z: job.hl.clearance,
        cut_z,
        top_z: job.hl.face_top,
        // #2832: the staged ladder's mode, read off Top Z and Cut Z as the old planner reads it.
        stepdown: match (job.hl.face_top, *stepdown) {
            (Some(t), Some(s)) => Some(params.ladder_stepdown(t, cut_z, s)),
            _ => *stepdown,
        },
        feed: *feed,
        plunge_feed: *plunge_feed,
        climb: *climb,
        blend_turns: *blend_turns,
        blend_radius: *blend_radius,
        holes: *holes,
        stock_top: job.stock_top,
    };
    // A body wider at its top than at its tip has a lead edge: no level may be deeper than it.
    let lead_height = job.tool.indexable.as_ref().filter(|_| job.d - job.tool.face_width() > 1e-6).map(|f| f.apmx);
    // The steel and the parts that stand over the lowest cut, outside the stock: the holder and the shank reach up, so no upper bound.
    let inside = |b: &[f64; 4]| b[0] >= rect[0] - 1e-6 && b[1] >= rect[1] - 1e-6 && b[2] <= rect[2] + 1e-6 && b[3] <= rect[3] + 1e-6;
    let steel: Vec<[f64; 4]> = job.steel.iter().filter(|b| b[5] > cut_z + 1e-6).map(|b| [b[0], b[1], b[3], b[4]]).filter(|b| !inside(b)).collect();
    let v2job = FaceV2Job { stock: rect, flat_width: job.tool.face_width(), lead_height, keep_out: &steel, steel_reach: job.steel_reach };
    let mut path = machining2d::face_v2(&fp, &v2job)?;
    path.notes.push(format!("{V2_EXPERIMENTAL} the path kernel planned this Face; it can be shown and simulated, and it cannot be posted"));
    Ok((open_rim(machining2d::face_v2_envelope(&fp, &v2job)?)?, path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::OpType;

    fn tool() -> Tool {
        crate::tools::catalog().into_iter().find(|(n, _)| *n == "EM-0600-4FL").map(|(_, t)| t).expect("catalog")
    }

    fn job(tool: &Tool) -> Job<'_> {
        Job {
            d: 6.0,
            hl: ResolvedHeights { clearance: 30.0, top: None, bottom: Some(20.0), face_top: None, retract: None },
            stock_top: Some(22.0),
            tool,
            framed: false,
            yawed: false,
            sketch: false,
            boundary: false,
            avoid: false,
            from_stock: true,
            stock: StockFacts { analytic: true, fidelity_known: true, carried: false, aabb_xy: None },
            ahead: false,
            steel: Vec::new(),
            steel_reach: 0.0,
        }
    }

    fn face() -> OpParams {
        crate::operation::seed_params(OpType::Face.ordinal())
    }

    fn why(params: &OpParams, j: &Job<'_>) -> String {
        let e = check(params, j).expect_err("V2 refuses").to_string();
        assert!(e.contains(V2_FACE) && e.contains("turn DEBUGGING V2 PATHS off for the old planner"), "{e}");
        e
    }

    #[test]
    fn each_job_value_that_v2_does_not_plan_is_refused_by_name() {
        let t = tool();
        assert!(check(&face(), &job(&t)).is_ok());
        let cases: [(&str, fn(&mut Job<'_>), &str); 10] = [
            ("tilt", |j| j.framed = true, "tilted 3+2"),
            ("yaw", |j| j.yawed = true, "rotated WCS"),
            ("dxf", |j| j.sketch = true, "DXF sketch"),
            ("model", |j| j.from_stock = false, "Stock as the source"),
            ("boundary", |j| j.boundary = true, "Boundary settings"),
            ("avoid", |j| j.avoid = true, "Do not touch"),
            ("carried", |j| j.stock.carried = true, "earlier setup carried"),
            ("model stock", |j| j.stock.analytic = false, "made from a model"),
            ("ahead", |j| j.ahead = true, "earlier operation cuts this stock"),
            ("no top", |j| j.stock_top = None, "remaining stock top"),
        ];
        for (name, edit, words) in cases {
            let mut j = job(&t);
            edit(&mut j);
            assert!(why(&face(), &j).contains(words), "{name}");
        }
    }

    #[test]
    fn a_ball_nose_and_a_pick_are_refused_by_name() {
        let ball = Tool { kind: ToolKind::BallNose, ..tool() };
        assert!(why(&face(), &job(&ball)).contains("known flat cutting width"));
        let t = tool();
        let mut p = face();
        if let OpParams::Face { picks, .. } = &mut p {
            picks.path.start.push(crate::path_picks::PathPick::xy(Point2::new(1.0, 2.0)));
        }
        assert!(why(&p, &job(&t)).contains("start point or an exit point"));
    }

    #[test]
    fn only_a_plain_rectangle_is_a_box() {
        let t = tool();
        let ring = |pts: &[(f64, f64)]| Region::new(vec![Loop::new(pts.iter().map(|&(x, y)| Point2::new(x, y)).collect()).expect("loop")]).expect("region");
        let rect = ring(&[(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)]);
        assert_eq!(box_of(&rect, &job(&t)).expect("a box"), [-20.0, -20.0, 20.0, 20.0]);
        let round: Vec<(f64, f64)> = (0..32).map(|i| (20.0 * (f64::from(i) * std::f64::consts::TAU / 32.0).cos(), 20.0 * (f64::from(i) * std::f64::consts::TAU / 32.0).sin())).collect();
        assert!(box_of(&ring(&round), &job(&t)).expect_err("round").to_string().contains("rectangular box stock"));
        let l_shape = ring(&[(-20.0, -20.0), (20.0, -20.0), (20.0, 0.0), (0.0, 0.0), (0.0, 20.0), (-20.0, 20.0)]);
        assert!(box_of(&l_shape, &job(&t)).is_err());
        let mut off = job(&t);
        off.stock.aabb_xy = Some([-20.0, -20.0, 21.0, 20.0]);
        assert!(box_of(&rect, &off).expect_err("a footprint that is not the box").to_string().contains("plain box"));
    }
}
