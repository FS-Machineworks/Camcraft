//! Law (c5), open stock under a band wider than the cutter (#9000). Law
//! (c) reads a shank or holder band only at boundary samples: the walls
//! of the region, of the stock and of the part at each cut plane. A band
//! that stands whole inside uncut stock has no wall under it, so a slot
//! one tool wide, cut deeper than the holder's bottom, was silent. This
//! law asks law (c)'s own question - does material stand over the band's
//! bottom, outside the flutes' kerf? - at rings of points inside the
//! band's disc, on the feeds that no reach law named.
//!
//! The material at a point is the LOWER of what this path left there
//! ([`Rest::surface_before`], less the part of the move already run) and
//! what the program ahead left there: each is a bound from above. Law
//! (c)'s own re-read asks the program ahead alone for the whole disc, so
//! ground that the program ahead cleared on one side of the band and this
//! path on the other keeps its hit there; here it is air on both sides.
//!
//! Domain: law (c4)'s ([`stands_down`]), feeds only, without the moves of
//! the canned cycles (law (e) reads those by their depth). A leaning band
//! is read as its cylinder, as law (c) reads it. A band wider than the
//! cutter by no more than the tolerance has no annulus to read: law
//! (c4)'s question is asked of it. The rings are samples: stock that
//! enters the disc by less than [`RIM_SAG`], or a post between the points
//! (3 mm for a D6 cutter in a D20 holder, 8 mm for D16 in D63), can be
//! missed at one point of the path; a feed along XY moves the rings on.
//!
//! Provenance: the shop rule that holder and shank stay clear of standing
//! stock (machine-tool handbooks) on our own rest model; the ring count
//! is the sagitta of a circular segment. No vendor source was consulted.

use super::band_read::{Slot, on_sample};
use super::kerf_reach::{buried, stands_down};
use super::prior::{column_ahead, past_the_stock, prior_surface};
use super::prior_bound::BlockMax;
use super::reach_points::{reach_cut, reach_points, reach_step};
use super::rest::Rest;
use super::sample_batch::{Column, band_column};
use super::solid_cap::SolidCap;
use super::types::{VerifyContext, Warning};
use super::upright::is_upright;
use crate::cl::{Move, MoveKind, Toolpath};
use crate::geo2d::Point2;
use crate::stock_sim::Columns;

/// How far stock may enter the disc between two points of its rim, mm.
const RIM_SAG: f64 = 0.05;
/// The most steps from the kerf to the rim.
const MAX_RINGS: usize = 6;

/// The program ahead's columns, with the block bound of #7104.
struct Ahead<'p, 'd> {
    columns: &'p Columns<'d>,
    blocks: Option<BlockMax>,
    z_tol: f64,
}

impl Ahead<'_, '_> {
    /// Whether the band's whole disc stands over the program ahead: the
    /// reading law (c)'s acquittal makes.
    fn clears(&self, pc: Point2, rad: f64, h0: f64) -> bool {
        let over = |top: f64| h0 >= top + self.z_tol;
        if self.blocks.as_ref().and_then(|b| b.bound(self.columns, pc, rad)).is_some_and(over) {
            return true;
        }
        match prior_surface(self.columns, pc, rad) {
            Some(top) => over(top),
            None => past_the_stock(self.columns, pc, rad),
        }
    }
}

struct Law<'r, 'c, 'a> {
    cx: &'r VerifyContext<'a>,
    rest: &'r Rest<'c, 'a>,
    /// `(bottom above the tip, radius, length)`, wider than the cutter.
    bands: Vec<(f64, f64, f64)>,
    /// The bands of those with no annulus outside the tolerance.
    skin: Vec<(f64, f64, f64)>,
    chord_tol: f64,
    tol: f64,
    grow: f64,
    step: f64,
    cap: Option<SolidCap<'r>>,
}

/// (c5) See the module doc. `others` are the findings of the laws before:
/// a move they name for its shank, holder or sweep is left to them.
/// `prior` is asked only when a move is named on this path's own rest.
#[allow(clippy::too_many_arguments)] // the law's inputs, each owned by the engine
pub(super) fn wide_reach<'p, 'd: 'p>(
    path: &Toolpath,
    cx: &VerifyContext,
    rest: &Rest,
    chord_tol: f64,
    others: &[&[Warning]],
    prior: impl FnOnce() -> Option<&'p Columns<'d>>,
    z_tol: f64,
    warns: &mut Vec<Warning>,
) {
    if stands_down(cx) {
        return;
    }
    let cutter = super::Cutter::judged(cx.tool, cx.cutter);
    let r = cx.tool.radius;
    let bands: Vec<(f64, f64, f64)> =
        cutter.shank_bands().into_iter().chain(cutter.holder_bands()).filter(|b| b.2 > 0.0 && b.1 > r).collect();
    let (tol, grow) = (cx.tightened(cx.gouge_tol), cx.band_growth());
    if bands.is_empty() {
        return;
    }
    let skin = bands.iter().copied().filter(|b| b.1 + grow - tol <= r + tol).collect();
    let narrow = bands.iter().map(|b| b.1).fold(f64::INFINITY, f64::min);
    let law = Law {
        cx,
        rest,
        skin,
        chord_tol,
        tol,
        grow,
        step: reach_step(narrow, &[], RIM_SAG),
        cap: SolidCap::of(cx.cap_solids, cx.model_excess),
        bands,
    };
    let named: std::collections::HashSet<usize> = others
        .iter()
        .flat_map(|w| w.iter())
        .filter_map(|w| match *w {
            Warning::ShankHit { at, .. } | Warning::SweepHit { at, .. } => Some(at),
            _ => None,
        })
        .collect();
    let cycles = path.cycles.iter().map(|c| c.first_move).min().unwrap_or(usize::MAX);
    let mut hits: Vec<usize> = Vec::new();
    for (i, m) in path.moves.iter().enumerate().take(cycles) {
        if !named.contains(&i) && law.meets(m, i, None) {
            hits.push(i);
        }
        if rest.law_failed() {
            return;
        }
    }
    if !hits.is_empty()
        && let Some(columns) = prior()
    {
        let ahead = Ahead { columns, blocks: BlockMax::new(columns), z_tol };
        hits.retain(|&i| path.moves.get(i).is_none_or(|m| law.meets(m, i, Some(&ahead))));
    }
    warns.extend(hits.into_iter().map(|at| Warning::ShankHit { at, part: false, point: None, short_mm: 0.0 }));
}

impl Law<'_, '_, '_> {
    /// Whether a band of feed `m` (move `i`) meets standing material.
    fn meets(&self, m: &Move, i: usize, ahead: Option<&Ahead>) -> bool {
        if m.kind == MoveKind::Rapid {
            return false;
        }
        let r = self.cx.tool.radius;
        let lean = m.axis.filter(|a| !is_upright(a));
        let top = |q: Point2| self.lower(q, self.rest.surface_before(q, i), ahead);
        let in_stock = |q: Point2| self.in_stock(q);
        if lean.is_none() && buried(m, self.cx, &self.skin, (self.chord_tol, self.step), &top, &in_stock) {
            return true;
        }
        let pts = reach_points(m, self.chord_tol, self.step);
        self.bands.iter().any(|&band| {
            band_column(lean, band.0, band.1, band.2, r).is_some_and(|col| {
                (0..pts.len()).any(|k| self.meets_at(m, i, pts.get(..=k).unwrap_or(&pts), k + 1 == pts.len(), band, &col, lean, ahead))
                    && !self.cap.as_ref().is_some_and(|c| c.clears(&pts, &col, self.grow))
            })
        })
    }

    /// Whether `q` stands over the stock. The region of a Slot off the
    /// stock is its own channel: the stock beside it is the outline's.
    fn in_stock(&self, q: Point2) -> bool {
        match (self.cx.stock, self.cx.stock_outline) {
            (None, Some(outline)) => outline.contains(q),
            _ => self.rest.in_stock(q),
        }
    }

    /// The lower of `own` and the column the program ahead left at `q`.
    /// A column that cannot be read leaves `own`.
    fn lower(&self, q: Point2, own: f64, ahead: Option<&Ahead>) -> f64 {
        ahead.and_then(|a| column_ahead(a.columns, q)).map_or(own, |t| own.min(t))
    }

    /// What stands at `q` of `before` once move `i` has run to the last
    /// point of `run`. A straight move's prefix is [`reach_cut`]'s; an
    /// arc's is the chords between the points, at the shallower Z as a
    /// ramp's span is. [`reach_cut`] clears an arc whole at each point, so
    /// a post inside its kerf, met by the band before the flutes, was air.
    fn less_run(&self, m: &Move, i: usize, run: &[(Point2, f64)], q: Point2, before: f64) -> f64 {
        let Some(&(p, z)) = run.last() else { return before };
        if m.arc.is_none() {
            return self.rest.less_partial(q, before, reach_cut(m, i, p, z).1.as_ref().map(|c| &c[..]));
        }
        let span = m.from.z.max(z);
        let tip = self.rest.less_partial(q, before, Some(&[(p, p, z, i)]));
        run.windows(2).fold(tip, |acc, w| match w {
            [a, b] => self.rest.less_partial(q, acc, Some(&[(a.0, b.0, span, i)])),
            _ => acc,
        })
    }

    /// [`Self::meets`] with the tip at the last point of `run`, the points
    /// of the move so far; `end`: that is the move's own end.
    #[allow(clippy::too_many_arguments)] // one reading: the move, its run, the band, its column and pose
    fn meets_at(
        &self,
        m: &Move,
        i: usize,
        run: &[(Point2, f64)],
        end: bool,
        band: (f64, f64, f64),
        col: &Column,
        lean: Option<[f64; 3]>,
        ahead: Option<&Ahead>,
    ) -> bool {
        let Some(&(p, z)) = run.last() else { return false };
        let pc = Point2::new(p.x + col.offx, p.y + col.offy);
        let rad = col.r_band + self.grow;
        // Contact within the tolerance is no meeting.
        let h0 = z + col.lo - col.dip + self.tol;
        if !(h0 < self.cx.stock_top_z && rad.is_finite() && pc.x.is_finite() && pc.y.is_finite()) {
            return false; // over the stock, or NonFinite's word
        }
        if ahead.is_some_and(|a| a.clears(pc, rad, h0 - self.tol)) {
            return false;
        }
        // At its end the move is one of the completed ones.
        let upto = if end { i + 1 } else { i };
        // The kerf, a hair outside the tolerance.
        let kerf = self.cx.tool.radius + self.tol + 1e-6;
        let inner = if lean.is_none() { kerf } else { 0.0 };
        rings(pc, inner, rad - self.tol, self.cx.tool.radius).any(|q| {
            let (dx, dy) = (q.x - p.x, q.y - p.y);
            if dx * dx + dy * dy < (kerf - 1e-7).powi(2) || !self.in_stock(q) {
                return false;
            }
            let own = self.rest.surface_before(q, upto);
            if own <= h0 {
                return false;
            }
            // The run is read last: an arc's costs one look at each chord.
            let left = self.lower(q, own, ahead);
            if left <= h0 {
                return false;
            }
            let surface = if end { left } else { self.less_run(m, i, run, q, left) };
            if surface <= h0 {
                return false;
            }
            // An axis with no direction is law (c)'s to name (#5645).
            matches!(on_sample(Slot::Open, lean, Some(band), self.grow, dx, dy, h0, surface, false), Slot::Stock | Slot::Part)
        })
    }
}

/// Points on rings from radius `inner` to `outer` about `c`, the rim
/// first, no more than `gap` apart in radius up to [`MAX_RINGS`] steps;
/// none when `outer` is not past `inner`. A ring's points stand so near
/// that a straight edge enters it by at most [`RIM_SAG`] unseen.
fn rings(c: Point2, inner: f64, outer: f64, gap: f64) -> impl Iterator<Item = Point2> {
    let width = outer - inner;
    let count = if width > 0.0 && width.is_finite() {
        // The cast saturates; the clamp bounds it.
        1 + ((width / gap.max(1e-3)).ceil() as usize).clamp(1, MAX_RINGS)
    } else {
        0
    };
    (0..count).flat_map(move |k| {
        let rad = outer - width * k as f64 / (count - 1).max(1) as f64;
        let half = (1.0 - RIM_SAG / rad.max(RIM_SAG)).clamp(-1.0, 1.0).acos();
        let n = ((std::f64::consts::PI / half.max(1e-3)).ceil() as usize).clamp(8, 96);
        (0..n).map(move |j| {
            let t = std::f64::consts::TAU * j as f64 / n as f64;
            Point2::new(c.x + rad * t.cos(), c.y + rad * t.sin())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rings_fill_the_annulus_and_a_bad_one_is_empty() {
        let c = Point2::new(3.0, -2.0);
        let pts: Vec<Point2> = rings(c, 3.0, 10.0, 3.0).collect();
        let rho = |q: &Point2| (q.x - c.x).hypot(q.y - c.y);
        assert!(pts.iter().all(|q| rho(q) > 3.0 - 1e-9 && rho(q) < 10.0 + 1e-9), "{pts:?}");
        assert!((rho(&pts[0]) - 10.0).abs() < 1e-9, "the rim first");
        // On the rim a straight edge enters by at most the sag between two points.
        let rim = pts.iter().filter(|q| rho(q) > 10.0 - 1e-6).count();
        assert!(10.0 * (1.0 - (std::f64::consts::PI / rim as f64).cos()) <= RIM_SAG + 1e-9, "{rim}");
        assert_eq!(rings(c, 3.0, 3.0, 3.0).count(), 0);
        assert_eq!(rings(c, 3.0, f64::NAN, 3.0).count(), 0);
        assert_eq!(rings(c, 3.0, f64::INFINITY, 3.0).count(), 0);
        assert!(rings(c, 0.0, 500.0, f64::NAN).count() <= 96 * (MAX_RINGS + 1));
    }
}
