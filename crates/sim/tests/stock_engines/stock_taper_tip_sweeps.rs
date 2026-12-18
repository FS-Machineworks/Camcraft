//! #3371: the column engine sweeps a flat- or ball-tip taper along an
//! oblique chord and along XY arcs (a helix and a level arc) exactly:
//! each column is held against a brute-force scan of the tool's own
//! bottom over the move, written here independently of `taper_tip`.
//! Split from `stock_taper_tip.rs` by the 400-line law.
//! Provenance: the swept-volume law (the lowest steel over a column is
//! the minimum over the move of the tool's bottom above it) and
//! RS-274's helical interpolation; our own self-made moves.
//!
//! Gate map (M4.4): covers camcraft_sim::stock_sim::{dexel_tip,
//! dexel_arc}.

use super::stock_taper_tip::{arc, ball_bottom, feed, flat_bottom, flat_tip, p, tapered_ball};
use camcraft_sim::cl::Move;
use camcraft_sim::geo2d::Point2;
use camcraft_sim::geometry::Point3;
use camcraft_sim::stock_sim::{simulate, Dexel, SimOp};

/// The lowest bottom over a straight chord by a dense scan of its
/// parameter, refined beside the coarse best (the bottom is convex in it).
fn chord_scan(q: Point2, a: Point3, b: Point3, bottom: &impl Fn(f64) -> f64, r: f64) -> Option<f64> {
    let at = |t: f64| {
        let rho = (q.x - a.x - (b.x - a.x) * t).hypot(q.y - a.y - (b.y - a.y) * t);
        (rho <= r).then(|| a.z + (b.z - a.z) * t + bottom(rho))
    };
    let n = 2000;
    let (mut best, mut tb) = (None::<f64>, 0.0);
    for i in 0..=n {
        let t = f64::from(i) / f64::from(n);
        if let Some(v) = at(t)
            && best.is_none_or(|w| v < w)
        {
            (best, tb) = (Some(v), t);
        }
    }
    for i in 0..=2000 {
        let t = (tb + (f64::from(i) / 1000.0 - 1.0) / f64::from(n)).clamp(0.0, 1.0);
        if let Some(v) = at(t) {
            best = Some(best.map_or(v, |w| w.min(v)));
        }
    }
    best
}

#[test]
fn an_oblique_chord_cuts_the_tip_as_the_scan_finds_it() {
    // A climbing, slanted chord: the column's cut is the least bottom
    // over the move, as a brute-force scan finds it.
    let (a, b) = (p(-6.0, -1.0, 2.0), p(7.0, 2.0, 6.0));
    for ball in [true, false] {
        let moves = [feed(a, b)];
        let (op, bottom, r): (SimOp, Box<dyn Fn(f64) -> f64>, f64) = if ball {
            (tapered_ball(&moves, 1.0, 10.0, 3.0), Box::new(|rho| ball_bottom(rho, 1.0, 10.0)), 3.0)
        } else {
            (flat_tip(&moves, 0.8, 15.0, 2.0), Box::new(|rho| flat_bottom(rho, 0.8, 15.0)), 2.0)
        };
        let mut dex = Dexel::block(-10.0, -5.0, 11.0, 6.0, 40.0, 0.23).expect("block");
        simulate(&mut dex, &[op]).expect("cut");
        let (mut n, mut tight) = (0, 0);
        for iy in 0..dex.ny {
            for ix in 0..dex.nx {
                let q = dex.center(ix, iy);
                let got = dex.top_at(ix + iy * dex.nx);
                match chord_scan(q, a, b, &bottom, r) {
                    Some(want) => {
                        assert!(got <= want + 1e-9 && got >= want - 2e-3, "{q:?} ball={ball}: {got} vs scan {want}");
                        n += 1;
                        tight += usize::from((got - want).abs() < 1e-6);
                    }
                    None => assert!(got >= 40.0 - 1e-9 || got > 2.0 + 1.0, "phantom cut at {q:?}: {got}"),
                }
            }
        }
        assert!(n > 1000 && tight * 10 >= n * 8, "ball={ball}: {tight} of {n} columns within 1e-6 of the scan");
    }
}

/// The lowest bottom over an XY arc by a dense scan of its travel,
/// refined beside the coarse best.
fn arc_scan(q: Point2, m: &Move, bottom: &impl Fn(f64) -> f64, r: f64) -> Option<f64> {
    let a = m.arc.expect("an arc");
    let o = a.center;
    let rad = (m.from.x - o.x).hypot(m.from.y - o.y);
    let a0 = (m.from.y - o.y).atan2(m.from.x - o.x);
    let a1 = (m.to.y - o.y).atan2(m.to.x - o.x);
    let span = if a.ccw { a1 - a0 } else { a0 - a1 }.rem_euclid(std::f64::consts::TAU);
    let dir = if a.ccw { 1.0 } else { -1.0 };
    if ((q.x - o.x).hypot(q.y - o.y) - rad).abs() > r + 1e-9 {
        return None;
    }
    let at = |t: f64| {
        let th = a0 + dir * span * t;
        let rho = (q.x - o.x - rad * th.cos()).hypot(q.y - o.y - rad * th.sin());
        (rho <= r).then(|| m.from.z + (m.to.z - m.from.z) * t + bottom(rho))
    };
    let n = 1500;
    let (mut best, mut tb) = (None::<f64>, 0.0);
    for i in 0..=n {
        let t = f64::from(i) / f64::from(n);
        if let Some(v) = at(t)
            && best.is_none_or(|b| v < b)
        {
            (best, tb) = (Some(v), t);
        }
    }
    for i in 0..=2000 {
        let t = (tb + (f64::from(i) / 1000.0 - 1.0) / f64::from(n)).clamp(0.0, 1.0);
        if let Some(v) = at(t) {
            best = Some(best.map_or(v, |b| b.min(v)));
        }
    }
    best
}

#[test]
fn an_xy_arc_cuts_the_tip_as_the_scan_finds_it() {
    // A helical quarter arc, descending, and a level half arc: each
    // column is the lowest steel the scan finds over the true arc.
    let (c, half, r, top) = (1.0, 10.0, 3.0, 40.0);
    let (w, fh, fr) = (0.8, 15.0, 2.0);
    let helix = arc(p(5.0, 0.0, 12.0), p(0.0, 5.0, 9.0), Point2::new(0.0, 0.0), true);
    let level = arc(p(4.0, 0.0, 10.0), p(-4.0, 0.0, 10.0), Point2::new(0.0, 0.0), false);
    let cases: [(&Move, bool); 4] = [(&helix, true), (&level, true), (&helix, false), (&level, false)];
    for (m, ball) in cases {
        let moves = [*m];
        let (op, bottom, rr): (SimOp, Box<dyn Fn(f64) -> f64>, f64) = if ball {
            (tapered_ball(&moves, c, half, r), Box::new(move |rho| ball_bottom(rho, c, half)), r)
        } else {
            (flat_tip(&moves, w, fh, fr), Box::new(move |rho| flat_bottom(rho, w, fh)), fr)
        };
        let mut dex = Dexel::block(-9.0, -9.0, 9.0, 9.0, top, 0.3).expect("block");
        simulate(&mut dex, &[op]).expect("cut");
        let (mut n, mut tight) = (0, 0);
        for iy in 0..dex.ny {
            for ix in 0..dex.nx {
                let q = dex.center(ix, iy);
                let got = dex.top_at(ix + iy * dex.nx);
                match arc_scan(q, m, &bottom, rr) {
                    Some(want) => {
                        // Exact atom, the scan an upper bound: at or below
                        // it, by no more than the scan's step can hide.
                        assert!(got <= want + 1e-9 && got >= want - 2e-3, "{q:?} ball={ball}: {got} vs scan {want}");
                        n += 1;
                        tight += usize::from((got - want).abs() < 1e-6);
                    }
                    None => assert!(got >= top - 1e-9 || got > 9.0 + 0.5, "phantom cut at {q:?}: {got}"),
                }
            }
        }
        assert!(n > 300 && tight * 10 >= n * 8, "ball={ball}: {tight} of {n} columns within 1e-6 of the scan");
    }
}
