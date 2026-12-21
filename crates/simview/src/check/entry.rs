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

/// The state of the check over the program.
#[derive(Default)]
pub struct Entry {
    chain: PlungeChain,
    t_no: u32,
    tool: Option<ToolSpec>,
    found: usize,
    plunges: usize,
    /// Whether a plunge passed the work limit of the probe.
    exhausted: bool,
    /// (T number, what is not stated): each is named one time.
    unstated: Vec<(u32, &'static str)>,
    /// The first and last line that the law cannot read.
    unread: Option<(usize, usize)>,
}

impl Entry {
    /// A section starts with this tool.
    pub fn section(&mut self, t_no: u32, tool: &ToolSpec) {
        self.chain = PlungeChain::default();
        self.t_no = t_no;
        self.tool = Some(*tool);
    }

    /// A move that is cut, or that follows a cut, at an indexed A.
    pub fn unread(&mut self, line: usize) {
        self.unread = Some(self.unread.map_or((line, line), |(a, b)| (a.min(line), b.max(line))));
    }

    /// Whether `mv` is a straight feed down.
    pub fn step(&mut self, mv: &Move) -> bool {
        self.chain.step(mv, TOL)
    }

    /// The highest material that the plunge takes, or `None` when it takes
    /// none. Upright cuts leave no material over air, so the material under
    /// the disc has one surface, and halving finds it.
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
        let (mut lo, mut hi) = (p.mv.to.z.max(floor), p.mv.from.z.min(z1));
        if lo >= hi || !material(lo)? {
            return Ok(None);
        }
        for _ in 0..HALVINGS {
            let mid = 0.5 * (lo + hi);
            if material(mid)? {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        // The probe shows material from `thr` under the surface down.
        Ok(Some(hi + thr))
    }

    /// Judge the plunge that takes the material read by [`Self::surface`].
    pub fn judge(&mut self, p: &Plunge<'_>, takes: Result<Option<f64>, ()>, report: &mut Report) {
        let (line, t) = (p.line, self.t_no);
        let Ok(takes) = takes else {
            self.exhausted = true;
            return report.not_judged(CHECK, &format!("line {line}: the plunge of T{t} exceeds the work limit of the disc probe"));
        };
        let (Some(surface), Some(tool)) = (takes, self.tool) else { return };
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
        // An unstated property is named above; the law judges the other one.
        let law = PlungeTool { center_cutting: tool.center_cut.unwrap_or(true), flute: tool.flute };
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
    pub fn close(&self, cell: f64, report: &mut Report) {
        if let Some((a, b)) = self.unread {
            report.not_judged(CHECK, &format!("lines {a}-{b}: a plunge at an indexed A, or after a cut at one, is not judged"));
        }
        if self.found == 0 && !self.exhausted && self.unstated.is_empty() && self.unread.is_none() {
            let what = match self.plunges {
                0 => "no straight plunge goes into material".to_owned(),
                n => format!("each straight plunge into material ({n}) is by a centre-cutting tool and inside its flute"),
            };
            report.pass(CHECK, &format!("{what} (cell {cell:.4} mm)"));
        }
    }
}
