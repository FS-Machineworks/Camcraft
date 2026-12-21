//! The straight plunge of an NC program into standing stock (#7967): a tool
//! that does not cut at its centre, and a plunge deeper than the flute.
//! Provenance: the shop practice that only a centre-cutting tool plunges
//! into solid stock and that a hole deeper than the flute packs its chips
//! (machine-tool handbooks), read on CamCraft's own stock models; no vendor
//! material consulted.
//!
//! Consecutive straight moves at one XY are one hole ([`PlungeChain`]): the
//! stock is read one time, before the first of them cuts, down to the lowest
//! end of the hole. So pecks, and a plunge split into feeds thinner than the
//! tolerance, do not hide the stock or the depth. Stock that stands only in
//! the rim band that the probe leaves out is named as not judged.

use super::{window_clear, Cutter, Dexel, Move, Point2, Warning};
use crate::cl::MoveKind;

/// The lateral share of a descent that still reads as a straight plunge
/// (0.01 is about 0.6 degrees from vertical).
const STRAIGHT: f64 = 0.01;
/// The cut lowers each column whose centre is within the tool radius. The rim
/// read stops this far inside it, so rounding at the circle is not stock, mm.
const RIM_EPS: f64 = 1e-9;

/// What stands under the tool before the first move of a hole.
#[derive(Clone, Copy, Debug)]
enum Standing {
    /// No stock deeper than the tolerance, down to the lowest end of the hole.
    Clear,
    /// Stock up to this height (NaN: a column that no number can read).
    Stock(f64),
    /// Stock up to this height in the rim band only, where the probe cannot
    /// tell a thin rim from the edge of a wall that a tool already cut; and
    /// the tool cannot make the plunge if the rim is stock.
    Rim(f64),
}

/// Whether `m` goes straight along Z.
fn straight(m: &Move, tol: f64) -> bool {
    let lateral = (m.to.x - m.from.x).hypot(m.to.y - m.from.y);
    m.arc.is_none() && lateral <= tol.max(STRAIGHT * (m.from.z - m.to.z).abs())
}

/// Whether `m` is a straight feed down.
fn plunges(m: &Move, tol: f64) -> bool {
    straight(m, tol) && m.kind != MoveKind::Rapid && m.to.z < m.from.z
}

/// What the plunge law reads of the tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlungeTool {
    /// The tool has an edge at its centre.
    pub center_cutting: bool,
    /// The flute length, mm; `None` does not judge the depth.
    pub flute: Option<f64>,
    /// True for a tool that opens or threads an existing hole (`Bore`,
    /// `Reamer`, `Tap`, `Counterbore`, `ThreadMill`): only standing stock
    /// at the tool's centre is a non-centre-cutting plunge.
    pub center_only: bool,
}

/// What is wrong with one plunge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlungeFault {
    NotCenterCutting,
    DeeperThanFlute { depth_mm: f64, flute_mm: f64 },
}

impl PlungeFault {
    /// The verify warning of the fault, at move `at`.
    fn warning(self, at: usize) -> Warning {
        match self {
            PlungeFault::NotCenterCutting => Warning::CenterCutPlunge { at },
            PlungeFault::DeeperThanFlute { depth_mm, flute_mm } => Warning::PlungeTooDeep { at, mm: depth_mm, limit_mm: flute_mm },
        }
    }
}

/// The straight moves at one XY, in program order. Each fault is named one
/// time for each hole, at the first move that has it.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlungeChain {
    xy: Option<Point2>,
    top: Option<f64>,
    center_named: bool,
    depth_named: bool,
    /// The stock before the hole's first plunge; `None` until it is read.
    standing: Option<Standing>,
    rim_named: bool,
}

impl PlungeChain {
    /// The XY axis of the current straight hole, if one is open.
    #[must_use]
    pub fn xy(&self) -> Option<Point2> {
        self.xy
    }

    /// Seed the hole's standing surface if it has not been recorded yet.
    pub fn seed_top(&mut self, top: f64) {
        self.top.get_or_insert(top);
    }

    /// Take the next move of the program. `true`: it is a straight feed
    /// down, to judge with [`Self::judge`] if it meets stock.
    pub fn step(&mut self, m: &Move, tol: f64) -> bool {
        let straight = straight(m, tol);
        if !(straight && self.same(m, tol)) {
            *self = Self { xy: straight.then(|| Point2::new(m.from.x, m.from.y)), ..Self::default() };
        }
        plunges(m, tol)
    }

    /// Whether `m` starts on the axis of the open hole.
    fn same(&self, m: &Move, tol: f64) -> bool {
        self.xy.is_some_and(|c| (m.from.x - c.x).hypot(m.from.y - c.y) <= tol)
    }

    /// Read the stock that stands before `rest[0]`, the first plunge of a
    /// hole, down to the lowest end of the hole in `rest`. A hole is read one
    /// time. `flush` cuts the moves before the plunge that are not cut yet; it
    /// runs when the stock before them shows stock. Returns whether it ran.
    pub(super) fn read(
        &mut self,
        dex: &mut Dexel,
        rest: &[&Move],
        cutter: &Cutter,
        tool: &PlungeTool,
        tol: f64,
        flush: Option<impl FnOnce(&mut Dexel)>,
    ) -> bool {
        let (None, Some(&m)) = (self.standing, rest.first()) else { return false };
        let hole = rest.iter().copied().take_while(|mv| straight(mv, tol) && self.same(mv, tol));
        let low = hole.filter(|mv| plunges(mv, tol)).map(|mv| mv.to.z).fold(m.to.z, f64::min);
        let mut standing = standing(dex, m, low, cutter, tool, tol);
        let flushed = match flush {
            Some(flush) if !matches!(standing, Standing::Clear) => {
                flush(dex);
                standing = self::standing(dex, m, low, cutter, tool, tol);
                true
            }
            _ => false,
        };
        // Stock above the start of the plunge is the rapid law's to name.
        if let Standing::Stock(top) = standing {
            self.top = Some(m.from.z.min(top));
        }
        self.standing = Some(standing);
        flushed
    }

    /// The warnings of the plunge `m`, move `at`, of the hole that [`Self::read`] read.
    pub(super) fn faults(&mut self, m: &Move, at: usize, tool: &PlungeTool, tol: f64) -> Vec<Warning> {
        let reaches = |top: f64| top.is_nan() || top - m.to.z > tol;
        match self.standing {
            Some(Standing::Stock(top)) if reaches(top) => self.judge(m, top, tool, tol).map(|f| f.warning(at)).collect(),
            Some(Standing::Rim(top)) if reaches(top) && !self.rim_named => {
                self.rim_named = true;
                vec![Warning::PlungeNotJudged { at }]
            }
            _ => Vec::new(),
        }
    }

    /// Judge the plunge `m` that takes stock standing up to `surface` (mm).
    /// A surface that no number can read falls back to the start of the move.
    pub fn judge(&mut self, m: &Move, surface: f64, tool: &PlungeTool, tol: f64) -> impl Iterator<Item = PlungeFault> + use<> {
        // Stock above the start of the move is the rapid law's to name.
        let top = *self.top.get_or_insert(m.from.z.min(surface));
        let center = (!tool.center_cutting && !self.center_named).then_some(PlungeFault::NotCenterCutting);
        self.center_named |= center.is_some();
        let depth_mm = top - m.to.z;
        let deep = tool
            .flute
            .filter(|flute| !self.depth_named && depth_mm.partial_cmp(&(flute + tol)).is_none_or(|o| o.is_gt()))
            .map(|flute_mm| PlungeFault::DeeperThanFlute { depth_mm, flute_mm });
        self.depth_named |= deep.is_some();
        center.into_iter().chain(deep)
    }
}

/// The stock that the hole of the plunge `m` takes, down to its lowest end `low`.
fn standing(dex: &Dexel, m: &Move, low: f64, cutter: &Cutter, tool: &PlungeTool, tol: f64) -> Standing {
    let q = Point2::new(m.to.x, m.to.y);
    if tool.center_only {
        return match dex.col(q).map(|k| dex.top_at(k)) {
            Some(top) if top.is_nan() || top - low > tol => Standing::Stock(top),
            _ => Standing::Clear,
        };
    }
    // The rapid probe's disc: a wall that the tool already cut is not stock.
    let d = (cutter.radius - tol.max(dex.cell * 0.25)).max(0.0);
    if let Some(top) = disc_top(dex, q, low, d, cutter, tol) {
        return Standing::Stock(top);
    }
    // The band from that disc to the radius. A tool that can make the plunge
    // in each case has a verdict: it cuts at its centre, inside its flute.
    let past = |top: f64, flute: f64| (m.from.z.min(top) - low).partial_cmp(&(flute + tol)).is_none_or(|o| o.is_gt());
    match disc_top(dex, q, low, (cutter.radius - RIM_EPS).max(0.0), cutter, tol) {
        Some(top) if !tool.center_cutting || tool.flute.is_some_and(|flute| past(top, flute)) => Standing::Rim(top),
        _ => Standing::Clear,
    }
}

/// The highest stock that a tool tip at `z` over `q` takes under the disc of
/// radius `d`, or `None` when it takes none deeper than `tol`.
fn disc_top(dex: &Dexel, q: Point2, z: f64, d: f64, cutter: &Cutter, tol: f64) -> Option<f64> {
    let rr = d + dex.cell * 0.5;
    if window_clear(dex, q.x, q.y, q.x, q.y, rr, z, tol) {
        return None;
    }
    let lo = |v: f64, o: f64| ((v - rr - o) / dex.cell).floor().max(0.0) as usize;
    let hi = |v: f64, o: f64, n: usize| ((v + rr - o) / dex.cell).ceil().min(n as f64) as usize;
    let mut worst: Option<f64> = None;
    let mut read = |top: f64, rho: f64| {
        // A column that no number can read is stock.
        if top.is_nan() || top - (z + cutter.lift_at(rho)) > tol {
            worst = Some(worst.map_or(top, |w| if w.is_nan() || top.is_nan() { f64::NAN } else { w.max(top) }));
        }
    };
    // A tool thinner than a cell still reads the column that it stands in.
    if let Some(k) = dex.col(q) {
        read(dex.top_at(k), 0.0);
    }
    for iy in lo(q.y, dex.y0)..hi(q.y, dex.y0, dex.ny) {
        for ix in lo(q.x, dex.x0)..hi(q.x, dex.x0, dex.nx) {
            let c = dex.center(ix, iy);
            let rho = (c.x - q.x).hypot(c.y - q.y);
            if rho <= d {
                read(dex.top_at(ix + iy * dex.nx), rho);
            }
        }
    }
    worst
}

#[cfg(test)]
#[path = "nc_plunge_tests.rs"]
mod tests;
