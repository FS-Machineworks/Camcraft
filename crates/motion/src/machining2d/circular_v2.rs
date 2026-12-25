//! Circular on the path kernel (#4888): each level of a round pocket or bore
//! is one unbroken path of G2/G3 arcs - the entry near the centre, a spiral
//! outwards, a ring just inside the wall, a half circle onto the wall, one
//! full circle on it, a half circle away from it that rises, and one lift. The entry
//! stage, the load stage and the converter of the kernel are used; no shared
//! stage changes, and the old planner is never called. The final moves are
//! the judge (`circular_v2_check`). A setting, a tool or a job that is not
//! planned is refused by name.
//! Provenance: our own design record `docs/decisions/4888-v2-circular.md`;
//! constant-step spiral clearing after Held, On the Computational Geometry
//! of Pocket Machining (1991); helical entry and the depth of cut against
//! the flute as in public machining handbooks.

use camcraft_pathkernel::entry::{ArcChoice, EntryChoice, EntryKind, EntryPlanner, EntryStage, Heights, MaterialChoice};
use camcraft_pathkernel::fit::FIT_TOL;
use camcraft_pathkernel::guide::{Curve, Family};
use camcraft_pathkernel::load::{LimitInput, StockRead, load_limit};
use camcraft_pathkernel::plan::{Cut, Plan, Step};
use camcraft_pathkernel::{Bounds, KernelRegion, Loop, MaterialSide, PlanePoint, Selection, ToolShape, Verdict, WorkPlane, region};

use super::{CircularParams, PassStart};
use crate::approach::DEFAULT_PLUNGE_HEIGHT;
use crate::cl::{MoveKind, PathBuilder, Toolpath};
use crate::entry::Entry3D;
use crate::geo2d::{Point2, Region};
use crate::geometry::Point3;
use crate::kernel_emit::{EmitFeeds, EmitHeights, LevelPlan, emit_levels};
use crate::links::Link;
use crate::machining2d::equal_steps::cut_levels_for;
use crate::machining2d::face::GenError;
use crate::machining2d::v2_links::supported_approach;
use crate::machining2d::v2_shared::{exit_at, named, refused};
use crate::machining2d::{Band, Obstacle};
use crate::plunge_law::CORE;

#[path = "circular_v2_check.rs"]
mod check;
#[path = "circular_v2_path.rs"]
mod path;
#[cfg(test)]
#[path = "circular_v2_tests.rs"]
mod tests;

use path::{Start, Track};

/// The text that leads each refusal that names a feature.
pub const V2_CIRCULAR: &str = "V2 circular";
/// The most turns of one level, and of all levels: the work bound of one plan.
const MAX_TURNS: f64 = 2000.0;
const MAX_WORK: f64 = 20_000.0;
/// The tolerance (mm) of the load reading.
const LOAD_TOL: f64 = 0.001;
/// The height (mm) above the material where a helix starts.
const HELIX_AIR: f64 = 0.5;
/// The sides of the outline that the entry stage reads; it stands outside the exact circle.
const SIDES: usize = 64;

/// The tool and the stock of one V2 Circular, beyond [`CircularParams`]. The top of the stock over the hole is
/// `links.approach.stock_top`: the ladder starts there. `raw_top` is the top of the stock ANYWHERE: an earlier operation
/// can lower the stock over the hole and leave a rib beside it, so the shank and the holder are read against `raw_top`.
#[derive(Clone, Debug, PartialEq)]
pub struct CircularV2Job<'a> {
    pub raw_top: f64,
    pub stock_bottom: f64,
    /// The flute (its length is the usable edge) and the other bands above it. A job with no flute is refused.
    pub flute: Option<Band>,
    pub bands: &'a [Band],
    /// The fixtures. The part is judged by the shared laws: a box of a facet of a round wall reaches into the hole.
    pub obstacles: &'a [Obstacle],
}

fn refuse(what: &str) -> GenError {
    refused(V2_CIRCULAR, what)
}

fn kernel<T, E: std::fmt::Display>(r: Result<T, E>) -> Result<T, GenError> {
    named(V2_CIRCULAR, r)
}

/// Each setting of `p` that V2 does not plan, refused by name, and the start that it asks for. Each field is named, so a
/// new field does not compile until its author decides.
fn supported(p: &CircularParams) -> Result<Start, GenError> {
    let CircularParams {
        center: _,
        radius: _,
        bottom_z: _,
        top_z: _,
        tool_diameter: _,
        stock_to_leave: _,
        stepover: _,
        stepdown: _,
        clearance_z: _,
        // No hop at the retract plane exists: it is only checked, as by the old planner.
        retract_z: _,
        feed: _,
        plunge_feed: _,
        climb: _,
        vault,
        pass_start,
        entry,
        helix_radius,
        links,
    } = p;
    if *vault {
        return Err(refuse("does not plan a Vault floor yet"));
    }
    if *pass_start == PassStart::Outside {
        return Err(refuse("cuts from the inside out: it does not plan Outside as the pass start (use Auto or Inside)"));
    }
    supported_approach(links).map_err(refuse)?;
    let crate::links::Links { transition, ramp_angle: _, helix_pitch, level, pass: _, max_stay_down: _, approach: _ } = links;
    if transition.is_some_and(|t| t != *entry) {
        return Err(refuse("does not plan a level transition that is not the entry yet: each level has the same entry"));
    }
    if *helix_pitch != 0.0 {
        return Err(refuse("does not plan a typed helix pitch yet: the ramp angle gives the pitch"));
    }
    if !matches!(level, Link::Clearance | Link::Auto) {
        return Err(refuse("does not plan a retract-plane or keep-down link between levels yet"));
    }
    match entry {
        Entry3D::Plunge => Ok(Start::Plunge),
        Entry3D::Helix => Ok(Start::Helix(*helix_radius)),
        Entry3D::Ramp => Err(refuse("does not plan a Ramp entry yet: use Plunge or Helix")),
        _ => Err(refuse("does not plan an Arc entry yet: use Plunge or Helix")),
    }
}

/// True when V2 refuses no setting of `p` by itself. The tool, the hole and the heights do not count.
#[must_use]
pub fn circular_v2_settings(p: &CircularParams) -> bool {
    supported(p).is_ok()
}

/// The entry against the end cutting edges: a tool that does not cut at its centre takes no plunge, and a helix so small
/// that the dead centre rubs over the core is refused.
fn centre_law(p: &CircularParams, start: Start) -> Result<(), GenError> {
    let (r, cuts) = (0.5 * p.tool_diameter, p.links.approach.center_cutting);
    match start {
        Start::Plunge if !cuts => Err(refuse("cannot plunge this tool: it does not cut at its centre. Set Entry to Helix")),
        Start::Helix(h) if h > r + 1e-9 => Err(refuse(&format!("cannot use a helix of radius {h:.3} mm: over the tool radius ({r:.3} mm) a core stays standing"))),
        Start::Helix(h) if !cuts && h < CORE * r - 1e-9 => {
            Err(refuse(&format!("cannot use a helix of radius {h:.3} mm: this tool does not cut at its centre, so its helix needs a radius of {:.3} mm or more", CORE * r)))
        }
        _ => Ok(()),
    }
}

/// The whole tool against the wall that stands beside it: each bite within the flute, and each band above the flute that
/// goes down to the top of the stock no wider than the cutter: contact counts, as in the shared shank law. The wall stands up to `raw_top`, all round the hole: the
/// stock is taken as solid, so a rib beside a hole that was faced lower is never missed.
fn assembly(job: &CircularV2Job<'_>, levels: &[(f64, f64)], r: f64) -> Result<(), GenError> {
    let Some(flute) = &job.flute else { return Err(refuse("needs the flute of the tool: its length is the usable edge, and none is known")) };
    for &(z, top) in levels {
        if top - z > flute.hi + 1e-6 {
            return Err(refuse(&format!("cannot cut a level of {:.3} mm at Z{z:.3}: it is deeper than the flute ({:.3} mm)", top - z, flute.hi)));
        }
        if let Some(b) = job.bands.iter().find(|b| z + b.lo <= job.raw_top + 1e-6 && b.r > r + 1e-6) {
            return Err(refuse(&format!(
                "cannot cut at Z{z:.3}: the {} (Ø{:.1}) is {:.3} mm too wide for the hole, from Z{:.3} up, and the stock beside the hole stands up to Z{:.3}",
                b.name, 2.0 * b.r, b.r - r, z + b.lo, job.raw_top
            )));
        }
    }
    Ok(())
}

/// The first fixture in the reach of a band: the tool centre goes up to `rc` from the centre, at each height from the
/// floor to the clearance plane. Contact counts (but the tip may run on the plane of what lies under the floor), and a clamp over the floor is as much in the way as one beside it.
fn steel(p: &CircularParams, job: &CircularV2Job<'_>, rc: f64) -> Result<(), GenError> {
    let c = p.center;
    for o in job.obstacles {
        let [x0, y0, _, x1, y1, top] = o.bx;
        let gap = (x0 - c.x).max(c.x - x1).max(0.0).hypot((y0 - c.y).max(c.y - y1).max(0.0));
        let hit = job.flute.iter().chain(job.bands).find(|b| (p.bottom_z + b.lo < top - 1e-9 || (b.lo > 0.0 && p.bottom_z + b.lo <= top + 1e-9)) && gap <= rc + b.r + 1e-9);
        // A box with a side that is no number hides nothing: it is a hit.
        if let Some(b) = hit.or_else(|| job.flute.as_ref().filter(|_| !o.bx.iter().all(|v| v.is_finite()))) {
            return Err(refuse(&format!("cannot keep the {} (Ø{:.1}) off the {}: it stands in the reach of the tool", b.name, 2.0 * b.r, o.who)));
        }
    }
    Ok(())
}

/// The stock of a level for the load stage: solid, less the disc that the entry opened, less the turns of the spiral
/// before the first one that is read.
struct Opened {
    r: f64,
    entry: (Point2, f64),
    before: Vec<path::Half>,
    ends: Vec<f64>,
}

impl StockRead for Opened {
    fn material_at(&self, q: Point2) -> Option<bool> {
        let turn = |h: &path::Half| (q.y >= 0.0) == h.upper && ((q.x - h.cx).hypot(q.y) - h.rad).abs() <= self.r;
        let gone = (q.x - self.entry.0.x).hypot(q.y - self.entry.0.y) <= self.entry.1 || self.before.iter().any(turn) || self.ends.iter().any(|x| (q.x - x).hypot(q.y) <= self.r);
        Some(!gone)
    }
    fn boundary(&self) -> Vec<&Loop> {
        Vec::new()
    }
}

/// The load stage on the final radii: no place of the level takes more than the stepover. The stage does not see
/// material that was cut less than one tool diameter of path earlier. The far side of a turn was cut half a turn earlier,
/// so the stage reads from the first turn whose half is one tool diameter long or more: before it the reading is higher
/// than the cut is. The turns before it are held by their radial step, which is at most the stepover. The widest
/// cut that it read (mm); none in a hole too small for one such turn.
fn load(t: &Track, area: &KernelRegion, r: f64, step: f64, start: Start) -> Result<Option<f64>, GenError> {
    let long = |rad: f64| std::f64::consts::PI * rad >= 2.0 * r;
    let r0 = t.xs.first().copied().unwrap_or(0.0);
    let Some(from) = (0..=t.turns).find(|k| long(r0 + *k as f64 * t.pitch)).map(|k| 2 * k) else { return Ok(None) };
    let entry = match start {
        Start::Plunge => (Point2::new(r0, 0.0), r),
        Start::Helix(h) => (Point2::new(0.0, 0.0), r + h),
    };
    let stock = Opened { r, entry, before: t.halves().take(from).collect(), ends: t.xs.iter().take(from + 1).copied().collect() };
    let mut line: Vec<Point2> = Vec::new();
    for k in from..t.xs.len().saturating_sub(1) {
        line.extend(t.points(k).into_iter().skip(usize::from(k > from)));
    }
    let input = kernel(LimitInput::new(step, LOAD_TOL))?;
    match load_limit(area, &stock, &input, &[line]) {
        Ok(Verdict::Done { out, fallbacks, .. }) if fallbacks.is_empty() => Ok(Some(out.worst)),
        Ok(_) => Err(refuse("could not read the load of the spiral as complete")),
        Err(e) => Err(refuse(&format!("is refused: {}", e.text()))),
    }
}

/// What each level shares: the area and the tool for the entry stage, and the finish step.
struct Shared<'a> {
    p: &'a CircularParams,
    area: KernelRegion,
    tool: ToolShape,
    choice: EntryChoice,
    kind: EntryKind,
    track: Track,
    start: Start,
}

impl<'a> Shared<'a> {
    fn new(p: &'a CircularParams, start: Start, track: Track, top: f64, flute: f64) -> Result<Self, GenError> {
        let r = 0.5 * p.tool_diameter;
        // The outline stands round the exact circle, so the area of the tool centre holds the whole circle `rc`. The
        // proofs on the final moves hold the wall, not this outline.
        let out = (track.rc + r) / (std::f64::consts::PI / SIDES as f64).cos();
        let ring = (0..SIDES).map(|k| (k as f64 / SIDES as f64 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| Point2::new(out * c, out * s)).collect();
        let selection = kernel(Selection::face(ring, vec![]))?;
        let bounds = kernel(Bounds::new(None, Region::empty(), top, p.bottom_z))?;
        let tool = kernel(ToolShape::disc(r, 0.0, p.links.approach.center_cutting, flute))?;
        let area = kernel(region(&selection, MaterialSide::Inside, &bounds, kernel(WorkPlane::setup_xy(p.bottom_z))?, tool, 0.0))?;
        let (kind, radius) = match start {
            Start::Plunge => (EntryKind::Plunge, None),
            Start::Helix(h) => (EntryKind::Helix, Some(h)),
        };
        let choice = kernel(EntryChoice::new(kind, 0.0, vec![]))?.with_material(kernel(MaterialChoice::new(p.links.ramp_angle, radius))?);
        Ok(Self { p, area, tool, choice, kind, track, start })
    }

    /// The path of the level at `z` under material up to `top`, about the origin.
    fn level(&self, z: f64, top: f64, finish: &Step, tool: &[&Band], raw_top: f64) -> Result<Toolpath, GenError> {
        let p = self.p;
        let air = if self.start == Start::Plunge { DEFAULT_PLUNGE_HEIGHT } else { HELIX_AIR }.min(p.clearance_z - top);
        let heights = kernel(Heights::new(top - z, air, p.clearance_z - z))?;
        let stage = kernel(EntryStage::new(heights, kernel(ArcChoice::new(self.tool.radius(), 90.0))?, FIT_TOL))?;
        let r0 = self.track.xs.first().copied().unwrap_or(0.0);
        // The first cut as the entry stage reads it: along +Y, so a helix that ends tangent to it is about the centre.
        let first = vec![kernel(PlanePoint::flat(Point2::new(r0, 0.0)))?, kernel(PlanePoint::flat(Point2::new(r0, r0)))?];
        let first = kernel(Cut::new(kernel(Curve::new(first, None, false, 0, Family::Row))?, None))?;
        let entry = match kernel(stage.entry(&first, &self.area, &Region::empty(), &self.choice))? {
            Verdict::Done { out, fallbacks, .. } if fallbacks.is_empty() && out.kind() == self.kind => out,
            Verdict::Done { out, .. } => return Err(refuse(&format!("cannot enter by a {}: the only entry that fits is a {}", self.kind.name(), out.kind().name()))),
            _ => return Err(refuse(&format!("cannot enter by a {}", self.kind.name()))),
        };
        if entry.arcs().iter().any(|a| a.centre().x.hypot(a.centre().y) > 1e-6) {
            return Err(refuse("cannot enter by a helix about the centre of the hole"));
        }
        let plan = kernel(Plan::new(vec![Step::Entry(entry), finish.clone(), Step::Exit(exit_at(V2_CIRCULAR, heights)?)]))?;
        let feeds = kernel(EmitFeeds::new(p.feed, p.plunge_feed, p.plunge_feed))?;
        let emitted = kernel(emit_levels(&[LevelPlan { plan: &plan, plane: kernel(WorkPlane::setup_xy(z))? }], kernel(EmitHeights::new(p.clearance_z, top))?, feeds))?;
        Ok(self.fast_down(&emitted.path, top + DEFAULT_PLUNGE_HEIGHT, tool, raw_top))
    }

    /// The first fed move straight down from the clearance plane as a rapid, down to `to` at most. Only where the whole
    /// tool stays in the hole that the levels above opened; else the move stays a feed.
    fn fast_down(&self, path: &Toolpath, to: f64, tool: &[&Band], raw_top: f64) -> Toolpath {
        let Some(from) = path.start() else { return Toolpath::new(Vec::new()) };
        let wall = self.track.rc + self.tool.radius();
        let mut b = PathBuilder::new(from);
        let mut todo = true;
        for m in &path.moves {
            let straight = m.kind == MoveKind::Plunge && m.arc.is_none() && m.from.x == m.to.x && m.from.y == m.to.y;
            if std::mem::take(&mut todo) && straight && m.from.z >= self.p.clearance_z - 1e-9 && m.from.z > to {
                let stop = to.max(m.to.z);
                if check::column_clear(tool, m.to.x.hypot(m.to.y), stop, raw_top, wall).is_none() {
                    b.push(MoveKind::Rapid, Point3::new(m.to.x, m.to.y, stop), None);
                }
            }
            todo &= straight || m.kind == MoveKind::Rapid;
            match m.arc {
                Some(a) => b.push_arc(m.kind, m.to, m.feed, a.center, a.ccw),
                None => b.push(m.kind, m.to, m.feed),
            }
        }
        b.finish()
    }
}

/// The V2 path of a Circular: for each level one unbroken path from the entry near the centre to the wall and away from
/// it. Refused, never cut in part, when anything cannot be proved.
pub fn circular_v2(p: &CircularParams, job: &CircularV2Job<'_>) -> Result<Toolpath, GenError> {
    let start = supported(p)?;
    let r = 0.5 * p.tool_diameter;
    if p.stepover > r {
        return Err(refuse(&format!("cannot use a stepover of {:.3} mm: it is over the tool radius ({r:.3} mm)", p.stepover)));
    }
    centre_law(p, start)?;
    p.validate()?;
    let Some(stock_top) = p.links.approach.stock_top.filter(|z| z.is_finite() && job.raw_top.is_finite()) else { return Err(refuse("needs the top of the stock, and none is known")) };
    let (top, raw_top) = (p.top_z.max(stock_top), job.raw_top.max(stock_top));
    if !(p.clearance_z > raw_top && p.clearance_z > top) {
        return Err(refuse(&format!("needs the clearance plane above the top of the stock (Z{:.3})", raw_top.max(top))));
    }
    if p.bottom_z < job.stock_bottom - 1e-6 || job.stock_bottom.is_nan() {
        return Err(refuse(&format!("cannot cut Z{:.3}: it is under the bottom of the stock (Z{:.3})", p.bottom_z, job.stock_bottom)));
    }
    if top - p.bottom_z <= 1e-6 {
        return Err(refuse("has no depth to cut: the floor is at the top of the stock"));
    }
    let rc = p.radius - p.stock_to_leave - r;
    if rc < path::MIN_ROOM - 1e-9 {
        return Err(refuse(&format!("has no room: a tool of {:.3} mm in a hole of {:.3} mm. Use Drill or Bore", p.tool_diameter, 2.0 * (p.radius - p.stock_to_leave))));
    }
    let sizes = path::sizes(V2_CIRCULAR, rc, r, p.stepover, start)?;
    // The work bound, before anything is allocated.
    let count = ((top - p.bottom_z) / p.stepdown).ceil().max(1.0);
    if !(sizes.turns <= MAX_TURNS && (sizes.turns + 1.0) * count <= MAX_WORK) {
        return Err(refuse(&format!("needs too much work ({:.0} turns on {count:.0} levels): use a larger stepover or stepdown", sizes.turns)));
    }
    let mut ladder = p.links.approach;
    ladder.stock_top = None;
    let mut above = top;
    let levels: Vec<(f64, f64)> = cut_levels_for(top, &ladder, p.bottom_z, p.stepdown)?.into_iter().map(|z| (z, std::mem::replace(&mut above, z))).collect();
    assembly(job, &levels, r)?;
    steel(p, job, rc)?;
    let flute = job.flute.as_ref().map_or(r, |b| b.hi);
    let s = Shared::new(p, start, path::track(sizes, rc, r), top, flute)?;
    let widest = load(&s.track, &s.area, r, p.stepover, start)?;
    let finish = Step::Finish(s.track.step(V2_CIRCULAR)?);
    let tool: Vec<&Band> = job.flute.iter().chain(job.bands).collect();
    let mut out = Toolpath::new(Vec::new());
    for &(z, above) in &levels {
        crate::cancel::check_inner()?;
        let one = s.level(z, above, &finish, &tool, raw_top)?;
        // Each level starts and ends at the clearance plane.
        if let (Some(end), Some(start)) = (out.end(), one.start()) {
            let mut b = PathBuilder::new(end);
            b.push(MoveKind::Rapid, start, None);
            out.moves.extend(b.finish().moves);
        }
        out.moves.extend(one.moves);
    }
    let mut out = path::placed(&out, p.center, !p.climb);
    let facts = check::Facts {
        at: p.center,
        rc,
        r,
        levels: &levels,
        raw_top,
        clearance: p.clearance_z,
        feed: p.feed,
        plunge_feed: p.plunge_feed,
        climb: p.climb,
        plunge: start == Start::Plunge && p.links.approach.center_cutting,
        angle: p.links.ramp_angle,
        bands: &tool,
    };
    check::judge(&out, &facts).map_err(|why| refuse(&why))?;
    let widest = widest.map_or(String::new(), |w| format!("; the widest cut read is {w:.2} mm"));
    out.notes.push(format!("{V2_CIRCULAR}: {} turns a level at a {:.3} mm step, then one circle on the wall{widest}", s.track.turns, s.track.pitch));
    Ok(out)
}
