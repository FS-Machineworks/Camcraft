//! The straight plunge of an NC program into standing stock (#7967): a tool
//! that does not cut at its centre, and a plunge deeper than the flute.
//! Provenance: the shop practice that only a centre-cutting tool plunges
//! into solid stock and that a hole deeper than the flute packs its chips
//! (machine-tool handbooks), read on CamCraft's own stock models; no vendor
//! material consulted.
//!
//! Consecutive straight moves at one XY are one hole ([`PlungeChain`]): the
//! depth is read from the stock surface before the first of them cuts, so
//! pecks and a plunge split into short feeds do not hide the depth.

use super::{window_clear, Cutter, Dexel, Move, MoveKind, Point2, Warning};

/// The lateral share of a descent that still reads as a straight plunge
/// (0.01 is about 0.6 degrees from vertical).
const STRAIGHT: f64 = 0.01;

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
        let lateral = (m.to.x - m.from.x).hypot(m.to.y - m.from.y);
        let straight = m.arc.is_none() && lateral <= tol.max(STRAIGHT * (m.from.z - m.to.z).abs());
        let same = self.xy.is_some_and(|c| (m.from.x - c.x).hypot(m.from.y - c.y) <= tol);
        if !(straight && same) {
            *self = Self { xy: straight.then(|| Point2::new(m.from.x, m.from.y)), ..Self::default() };
        }
        straight && m.kind != MoveKind::Rapid && m.to.z < m.from.z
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

/// The highest stock that the plunge `m` takes under the cutter's disc (or
/// at its centre alone when `center_only`), or `None` when it takes none
/// deeper than `tol`.
pub(super) fn plunge_top(dex: &Dexel, m: &Move, cutter: &Cutter, center_only: bool, tol: f64) -> Option<f64> {
    let (q, z) = (Point2::new(m.to.x, m.to.y), m.to.z);
    if center_only {
        let top = dex.col(q).map(|k| dex.top_at(k))?;
        return (top.is_nan() || top - z > tol).then_some(top);
    }
    // The rapid probe's disc: a wall that the tool already cut is not stock.
    let d = (cutter.radius - tol.max(dex.cell * 0.25)).max(0.0);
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

/// The warnings of the plunge `m`, move `at`, on the stock before it.
pub(super) fn faults(chain: &mut PlungeChain, m: &Move, at: usize, surface: f64, tool: &PlungeTool, tol: f64) -> impl Iterator<Item = Warning> + use<> {
    chain.judge(m, surface, tool, tol).map(move |f| f.warning(at))
}

#[cfg(test)]
mod tests {
    use super::super::{simulate_and_check_rapids, StockRapidSection};
    use super::*;
    use crate::cl::{ArcMove, ArcPlane};
    use crate::geometry::Point3;
    use crate::stock_sim::SimOp;
    use crate::tools::ToolGeom;

    const FLUTE: f64 = 12.0;

    /// The path through `points` as feeds (`true`) and rapids (`false`).
    fn path(points: &[(bool, f64, f64)]) -> Vec<Move> {
        let mut at = Point3::new(-15.0, 0.0, 25.0);
        points
            .iter()
            .map(|&(feed, x, z)| {
                let to = Point3::new(x, 0.0, z);
                let m = if feed { Move::new(MoveKind::Feed, at, to, Some(300.0)) } else { Move::new(MoveKind::Rapid, at, to, None) };
                at = to;
                m
            })
            .collect()
    }

    fn run(moves: &[Move], center_cutting: bool) -> Vec<Warning> {
        let geom = ToolGeom {
            radius: 2.0,
            nose_radius: 0.0,
            flute_len: FLUTE,
            shank_radius: 2.0,
            shank_len: 20.0,
            holder_radius: 10.0,
            holder_len: 30.0,
        };
        let mut dex = Dexel::block(-10.0, -10.0, 10.0, 10.0, 20.0, 0.25).expect("block");
        let section = StockRapidSection {
            op: SimOp { moves, radius: 2.0, ball: false, cone: None, corner: None },
            cutter: Cutter::flat(&geom),
            plunge: Some(PlungeTool { center_cutting, flute: Some(FLUTE), center_only: false }),
        };
        let out = simulate_and_check_rapids(&mut dex, &[section], 0.02, 1e-6).expect("sim");
        out.into_iter().flat_map(|(_, w)| w).collect()
    }

    fn deep(w: &[Warning]) -> Option<(usize, f64)> {
        w.iter().find_map(|w| match w {
            Warning::PlungeTooDeep { at, mm, .. } => Some((*at, *mm)),
            _ => None,
        })
    }

    #[test]
    fn a_plunge_past_the_flute_is_named_and_one_inside_it_is_clean() {
        let (at, mm) = deep(&run(&path(&[(false, 0.0, 25.0), (true, 0.0, 0.5)]), true)).expect("named");
        assert_eq!(at, 1);
        assert!((mm - 19.5).abs() < 1e-9, "{mm}");
        assert_eq!(run(&path(&[(false, 0.0, 25.0), (true, 0.0, 8.5)]), true), vec![]);
    }

    #[test]
    fn pecks_and_split_feeds_do_not_hide_the_depth() {
        let split = path(&[(false, 0.0, 25.0), (true, 0.0, 10.0), (true, 0.0, 0.5)]);
        assert_eq!(deep(&run(&split, true)).map(|d| d.0), Some(2));
        let pecks = path(&[(false, 0.0, 25.0), (true, 0.0, 12.0), (false, 0.0, 25.0), (false, 0.0, 12.5), (true, 0.0, 4.0)]);
        assert_eq!(deep(&run(&pecks, true)).map(|d| d.0), Some(4));
    }

    #[test]
    fn level_plunges_in_a_cut_slot_stay_clean_below_the_flute_depth() {
        // Five levels of 3 mm: the last plunge starts 12 mm and ends 15 mm deep.
        let mut points = vec![(false, -15.0, 25.0)];
        for k in 1..=5 {
            let z = 20.0 - 3.0 * f64::from(k);
            points.extend([(true, -5.0, z + 3.0), (true, -5.0, z), (true, 5.0, z), (true, -5.0, z)]);
        }
        assert_eq!(deep(&run(&path(&points), true)), None);
    }

    #[test]
    fn a_tool_that_is_not_centre_cutting_is_named_in_stock_only() {
        let plunge = path(&[(false, 0.0, 25.0), (true, 0.0, 17.0)]);
        assert_eq!(run(&plunge, false), vec![Warning::CenterCutPlunge { at: 1 }]);
        assert_eq!(run(&plunge, true), vec![]);
        // Outside the block, and a ramp down the open side of it.
        assert_eq!(run(&path(&[(true, -15.0, 5.0)]), false), vec![]);
        assert_eq!(run(&path(&[(true, -15.0, 19.0), (true, 9.0, 17.0), (false, 9.0, 25.0), (true, 9.0, 17.0)]), false), vec![]);
    }

    #[test]
    fn an_arc_that_ends_above_its_start_is_no_plunge() {
        let mut m = Move::new(MoveKind::Feed, Point3::new(0.0, 0.0, 20.0), Point3::new(0.0, 0.0, 19.0), Some(300.0));
        m.arc = Some(ArcMove { center: Point2::new(3.0, 0.0), ccw: true, plane: ArcPlane::Xy });
        assert!(!PlungeChain::default().step(&m, 0.02));
        m.arc = None;
        assert!(PlungeChain::default().step(&m, 0.02));
    }

    #[test]
    fn a_surface_that_no_number_reads_is_judged_from_the_start_of_the_move() {
        let m = Move::new(MoveKind::Feed, Point3::new(0.0, 0.0, 20.0), Point3::new(0.0, 0.0, 1.0), Some(300.0));
        let tool = PlungeTool { center_cutting: true, flute: Some(FLUTE), center_only: false };
        let faults: Vec<_> = PlungeChain::default().judge(&m, f64::NAN, &tool, 0.02).collect();
        assert_eq!(faults, vec![PlungeFault::DeeperThanFlute { depth_mm: 19.0, flute_mm: FLUTE }]);
    }

    #[test]
    fn a_center_only_tool_passes_an_existing_hole_and_fails_solid_stock() {
        let geom = |r: f64| ToolGeom {
            radius: r,
            nose_radius: 0.0,
            flute_len: FLUTE,
            shank_radius: r,
            shank_len: 20.0,
            holder_radius: 10.0,
            holder_len: 30.0,
        };
        let mut dex = Dexel::block(-10.0, -10.0, 10.0, 10.0, 20.0, 0.25).expect("block");
        let drill = path(&[(false, 0.0, 25.0), (true, 0.0, 5.0), (false, 0.0, 25.0)]);
        let bore = path(&[(false, 0.0, 25.0), (true, 0.0, 6.0)]);
        let sections = [
            StockRapidSection {
                op: SimOp { moves: &drill, radius: 4.75, ball: false, cone: None, corner: None },
                cutter: Cutter::flat(&geom(4.75)),
                plunge: None,
            },
            StockRapidSection {
                op: SimOp { moves: &bore, radius: 5.0, ball: false, cone: None, corner: None },
                cutter: Cutter::flat(&geom(5.0)),
                plunge: Some(PlungeTool { center_cutting: false, flute: None, center_only: true }),
            },
        ];
        let out = simulate_and_check_rapids(&mut dex, &sections, 0.02, 1e-6).expect("sim");
        assert!(out.is_empty(), "{out:?}");

        let mut solid = Dexel::block(-10.0, -10.0, 10.0, 10.0, 20.0, 0.25).expect("block");
        let out = simulate_and_check_rapids(&mut solid, &sections[1..], 0.02, 1e-6).expect("sim");
        assert_eq!(out, vec![(0, vec![Warning::CenterCutPlunge { at: 1 }])]);
    }
}
