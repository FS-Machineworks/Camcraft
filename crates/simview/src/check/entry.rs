//! The entry check of `camcraft-sim check` (#7967): a straight feed plunge
//! into material by a tool with no edge at its centre, or deeper than the
//! flute, named on its NC line. A property that the T map does not state is
//! named as not judged, never taken as a pass.
//! Provenance: the plunge law of the `verify` module (shop practice from
//! machine-tool handbooks), read on the stock field of the stock check.

use camcraft_sim::cl::Move;
use camcraft_sim::geometry::Point3;
use camcraft_sim::stock_sim::Stock;
use camcraft_sim::verify::{PlungeChain, PlungeFault, PlungeTool};

use super::args::ToolSpec;
use super::report::{Frame, Position, Report};
use super::stock::disc_in_material;

const CHECK: &str = "entry";
/// The lateral slack of a straight move, and the depth slack, mm.
const TOL: f64 = 0.01;
/// Halvings of the surface search: 1 m of stock to under 0.001 mm.
const HALVINGS: usize = 20;
/// Stock-distance reads allowed for one plunge.
const MAX_READS: usize = 2_000_000;

/// One plunge to judge: the move in the stock frame, its NC line, the tool
/// radius and the stock's Z span.
pub struct Plunge<'a> {
    pub mv: &'a Move,
    pub line: usize,
    pub r: f64,
    pub z: [f64; 2],
}

/// The standing stock and deepest reach of the straight hole currently open.
#[derive(Clone, Copy, Debug)]
struct Hole {
    surface: Option<f64>,
    top: f64,
    min_z: f64,
    resolved: bool,
    under_res: Option<(usize, f64)>,
}

/// The state of the check over the program.
#[derive(Default)]
pub struct Entry {
    chain: PlungeChain,
    t_no: u32,
    tool: Option<ToolSpec>,
    hole: Option<Hole>,
    found: usize,
    plunges: usize,
    /// Whether a plunge passed the work limit of the probe.
    exhausted: bool,
    /// (T number, what is not stated): each is named one time.
    unstated: Vec<(u32, &'static str)>,
    /// Straight holes whose deepest cut into stock stayed under the probe resolution.
    unresolved: Vec<(usize, u32, f64)>,
    /// The first and last line that the law cannot read.
    unread: Option<(usize, usize)>,
}

impl Entry {
    /// Record any open under-resolution hole before switching away from it.
    fn finish_hole(&mut self) {
        if let Some(hole) = self.hole.take()
            && !hole.resolved
            && let Some((line, depth)) = hole.under_res
        {
            self.unresolved.push((line, self.t_no, depth));
        }
    }

    /// A section starts with this tool.
    pub fn section(&mut self, t_no: u32, tool: &ToolSpec) {
        self.finish_hole();
        self.chain = PlungeChain::default();
        self.t_no = t_no;
        self.tool = Some(*tool);
    }

    /// A move that is cut, or that follows a cut, at an indexed A.
    pub fn unread(&mut self, line: usize) {
        self.finish_hole();
        self.chain = PlungeChain::default();
        self.unread = Some(self.unread.map_or((line, line), |(a, b)| (a.min(line), b.max(line))));
    }

    /// Whether `mv` is a straight feed down.
    pub fn step(&mut self, mv: &Move) -> bool {
        let prev_xy = self.chain.xy();
        let plunge = self.chain.step(mv, TOL);
        let cur_xy = self.chain.xy();
        if prev_xy.is_some_and(|p| cur_xy.is_none_or(|c| (c.x - p.x).hypot(c.y - p.y) > TOL)) {
            self.finish_hole();
        }
        plunge
    }

    /// Whether the current straight hole still needs its initial stock surface.
    #[must_use]
    pub fn needs_surface(&self) -> bool {
        self.hole.is_none()
    }

    /// The highest standing stock in the hole column before its first move,
    /// or `None` when none stands above the bottom floor. Upright cuts leave
    /// no material over air, so halving over `[floor, z1]` finds it even when
    /// individual steps are thinner than the stock cell.
    ///
    /// # Errors
    /// The plunge needs more stock reads than the limit.
    pub fn surface(&self, stock: &Stock, p: &Plunge<'_>) -> Result<Option<f64>, ()> {
        let cell = stock.cell();
        let thr = cell.max(TOL);
        let [z0, z1] = p.z;
        let mut reads = MAX_READS;
        let mut material = |z: f64| disc_in_material(stock, Point3::new(p.mv.to.x, p.mv.to.y, z), (p.r - cell).max(0.0), thr, &mut reads);
        // The lowest plane that can show `thr` of material over the bottom.
        let floor = z0 + (1.25 * thr).min(0.5 * (z1 - z0));
        if floor >= z1 || !material(floor)? {
            return Ok(None);
        }
        let (mut lo, mut hi) = (floor, z1);
        for _ in 0..HALVINGS {
            let mid = 0.5 * (lo + hi);
            if material(mid)? {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        // The probe shows material from `thr` under the surface down.
        Ok(Some((hi + thr).min(z1)))
    }

    /// Record the stock surface that stood before the current hole's first move.
    pub fn start_hole(&mut self, p: &Plunge<'_>, takes: Result<Option<f64>, ()>, report: &mut Report) {
        let Ok(surface) = takes else {
            self.exhausted = true;
            self.hole = Some(Hole { surface: None, top: p.mv.from.z, min_z: p.mv.to.z, resolved: true, under_res: None });
            return report.not_judged(
                CHECK,
                &format!("line {}: the plunge of T{} exceeds the work limit of the disc probe", p.line, self.t_no),
            );
        };
        let top = surface.map_or(p.mv.from.z, |s| p.mv.from.z.min(s));
        self.hole = Some(Hole { surface, top, min_z: p.mv.to.z, resolved: false, under_res: None });
    }

    /// Judge the plunge move against the accumulated depth of the whole hole.
    pub fn judge(&mut self, p: &Plunge<'_>, cell: f64, report: &mut Report) {
        let Some(mut hole) = self.hole else { return };
        let Some(surface) = hole.surface else { return };
        hole.min_z = hole.min_z.min(p.mv.to.z);
        let thr = cell.max(TOL);
        let into_stock = surface - hole.min_z;
        if into_stock <= TOL {
            self.hole = Some(hole);
            return;
        }
        if into_stock <= thr {
            let line = hole.under_res.map_or(p.line, |(l, _)| l);
            hole.under_res = Some((line, into_stock));
            self.hole = Some(hole);
            return;
        }
        let first_resolved = !hole.resolved;
        hole.resolved = true;
        hole.under_res = None;
        self.hole = Some(hole);

        let (line, t) = (p.line, self.t_no);
        let Some(tool) = self.tool else { return };
        if first_resolved {
            self.plunges += 1;
            let missing = [
                (tool.center_cut.is_none(), "if it cuts at its centre (center-cut or no-center-cut)"),
                (tool.flute.is_none(), "its flute length (flute=)"),
            ];
            for (_, what) in missing.into_iter().filter(|(m, _)| *m) {
                if !self.unstated.contains(&(t, what)) {
                    self.unstated.push((t, what));
                    report.not_judged(CHECK, &format!("line {line}: T{t} plunges straight into material, and the T map does not state {what}"));
                }
            }
        }
        self.chain.seed_top(hole.top);
        // An unstated property is named above; the law judges the other one.
        let law = PlungeTool { center_cutting: tool.center_cut.unwrap_or(true), flute: tool.flute, center_only: false };
        let to = p.mv.to;
        for fault in self.chain.judge(p.mv, surface, &law, TOL) {
            self.found += 1;
            let why = match fault {
                PlungeFault::NotCenterCutting => "and it does not cut at its centre".to_owned(),
                PlungeFault::DeeperThanFlute { depth_mm, flute_mm } => format!("{depth_mm:.3} mm deep, past its {flute_mm:.3} mm flute"),
            };
            let what = format!("line {line}: T{t} plunges straight into material at X{:.3} Y{:.3} Z{:.3}, {why}", to.x, to.y, to.z);
            report.fail_at(CHECK, &what, Position { x: to.x, y: to.y, z: to.z, frame: Frame::Stock });
        }
    }

    /// The verdict of the whole program.
    pub fn close(&mut self, cell: f64, report: &mut Report) {
        self.finish_hole();
        let thr = cell.max(TOL);
        for &(line, t, depth) in &self.unresolved {
            report.not_judged(
                CHECK,
                &format!("line {line}: T{t} plunges {depth:.3} mm into material, under the {thr:.4} mm stock probe resolution"),
            );
        }
        if let Some((a, b)) = self.unread {
            report.not_judged(CHECK, &format!("lines {a}-{b}: a plunge at an indexed A, or after a cut at one, is not judged"));
        }
        if self.found == 0 && !self.exhausted && self.unstated.is_empty() && self.unread.is_none() && self.unresolved.is_empty() {
            let what = match self.plunges {
                0 => "no straight plunge goes into material".to_owned(),
                n => format!("each straight plunge into material ({n}) is by a centre-cutting tool and inside its flute"),
            };
            report.pass(CHECK, &format!("{what} (cell {cell:.4} mm)"));
        }
    }
}
