//! The #3933 pins: kernel Offset rings (constant engagement on the rings)
//! is one continuous spiral that ends in the wall ring. On the disc pocket,
//! a rectangle pocket and two lobes joined by a neck: the rings form one
//! cutting path per chain of nested levels with no link between rings but
//! the join onto the wall ring; the wall ring is the last cut, at the
//! finish offset; after the core the spiral reads within the load on round
//! walls, and each read above it (the core, a sharp corner) is named; the
//! kernel laws hold. Where the spiral cannot be made (an island), the
//! rings are cut one by one with a named fallback.

use camcraft_pathkernel::guide::Family;
use camcraft_pathkernel::link::Hop;
use camcraft_pathkernel::load::{FRESH_CUT, LoadControl, PLAN_TOL, Reach, SPIRAL_BREAK, SPIRAL_CORNER, SPIRAL_FALLBACK};
use camcraft_pathkernel::plan::Step;
use camcraft_pathkernel::{KernelRegion, MaterialSide, Point2, Refusal, Verdict};

use super::guide_kit::{pocket, rect};
use super::kit::{Case, Law, Run, assert_held, outside, planar, poly, poly_dist, run};
use super::l6_load::check_l6;
use super::load_stage::{Fixture, case, fixtures, kernel, notes, over};
use super::order_link::stock_box;
use super::registry::check_all;

/// A 30 x 20 rectangle pocket for a tool of radius 2: straight walls and
/// the sharp corners of offset rings.
fn rectangle(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    Ok(pocket(rect(-15.0, -10.0, 15.0, 10.0), vec![], 2.0))
}

/// The disc, the rectangle and the two lobes (the fixtures of K3 without
/// the island), each with the constant engagement of Offset rings.
fn spiral_cases() -> Vec<(Fixture, Case)> {
    let mut fx: Vec<Fixture> = fixtures().into_iter().filter(|f| f.name != "pocket with an island").collect();
    fx.push(Fixture { name: "rectangle pocket", region: rectangle, step: 1.0, load: 0.25, stock: stock_box() });
    fx.into_iter()
        .map(|f| {
            let c = case(&f, LoadControl::constant(f.load, Reach::Rings).unwrap());
            (f, c)
        })
        .collect()
}

fn load_fallbacks(r: &Run) -> Vec<&'static str> {
    match &r.controlled {
        Verdict::Done { fallbacks, .. } => fallbacks.iter().map(|f| f.used()).collect(),
        _ => vec![],
    }
}

fn near(a: Point2, b: Point2) -> bool {
    (a.x - b.x).hypot(a.y - b.y) <= 1e-6
}

#[test]
fn k3_offset_rings_are_one_spiral_that_ends_in_the_wall_ring() {
    for (f, c) in spiral_cases() {
        let r = run(&kernel(f.load), &c, Default::default()).unwrap();
        assert!(load_fallbacks(&r).is_empty(), "{}: the spiral is made, no fallback: {:?}", f.name, notes(&r));
        assert!(!notes(&r).iter().any(|n| n.contains(SPIRAL_BREAK)), "{}: the spiral does not break: {:?}", f.name, notes(&r));
        let curves = r.controlled.out().unwrap().set().curves().to_vec();
        let (wall, spiral) = curves.split_last().unwrap();
        // The wall ring: the last cut, closed, at the finish offset (on the
        // edge of the cutter-centre area), the guide's own ring restarted.
        let center = planar(&r.region).unwrap().center().clone();
        assert!(wall.closed() && wall.family() == Family::Ring, "{}: the last cut is the wall ring", f.name);
        let guide = r.guide.out().unwrap().curves();
        assert!(guide.iter().any(|g| g.same_cut(wall)), "{}: the wall ring is a guide ring", f.name);
        let edge: Vec<Vec<Point2>> = center.loops().iter().map(|l| l.points().to_vec()).collect();
        assert!(poly(wall).iter().all(|q| edge.iter().any(|l| poly_dist(*q, l) <= 1e-6)), "{}: the wall ring is at the finish offset", f.name);
        // Each other cut is an open spiral; on a pocket of one chain of
        // nested levels (the disc, the rectangle) there is exactly one.
        assert!(spiral.iter().all(|c| !c.closed()), "{}: the rings before the wall are open spiral cuts", f.name);
        if f.name != "two lobes and a neck" {
            assert_eq!(spiral.len(), 1, "{}: one spiral from the core to the wall", f.name);
        }
        let end = spiral.last().unwrap().pts().last().unwrap().at();
        assert!(near(end, wall.pts()[0].at()), "{}: the spiral ends on the seam of the wall ring", f.name);
        // Each cut stays in the cutter-centre area.
        for cv in &curves {
            assert!(poly(cv).iter().all(|q| outside(&center, *q) <= 1e-6), "{}: each cut stays in the area", f.name);
        }
        // The plan: the join onto the wall ring is a stay-down link of no
        // length; no other link is between the rings of one chain.
        let steps = r.plan.steps();
        let cuts = steps.iter().filter(|s| matches!(s, Step::Cut(_))).count();
        assert_eq!(cuts, curves.len(), "{}: one cut for each curve", f.name);
        let last_link = steps.iter().rev().find_map(|s| if let Step::Link(h) = s { Some(h) } else { None }).unwrap();
        match last_link {
            Hop::Stay(p) => assert!(p.points().iter().all(|q| near(*q, end)), "{}: the wall join has no length: {:?}", f.name, p.points()),
            Hop::Lift(why) => panic!("{}: the wall join lifts: {why:?}", f.name),
        }
        eprintln!("{}: {} spiral cut(s) and the wall ring; {} plan steps", f.name, spiral.len(), steps.len());
    }
}

#[test]
fn k3_the_spiral_holds_the_load_after_its_core_and_names_each_cut_above_it() {
    for (f, c) in spiral_cases() {
        let r = run(&kernel(f.load), &c, Default::default()).unwrap();
        let cap = f.load * (1.0 + PLAN_TOL);
        let (hot, unnamed, worst) = over(&r, &c, cap);
        let ctl = r.controlled.out().unwrap();
        let reasons: Vec<&str> = ctl.over().iter().map(|o| o.reason()).collect();
        eprintln!("{}: {} records, {hot} hot reads on the walk ({unnamed} unnamed), worst {worst:.3}; {:?}", f.name, reasons.len(), notes(&r));
        assert_eq!(unnamed, 0, "{}: no unnamed cut above the limit", f.name);
        assert!(reasons.iter().all(|w| [FRESH_CUT, SPIRAL_CORNER].contains(w)), "{}: {reasons:?}", f.name);
        if f.name == "disc pocket" {
            // A round wall: only the core lap reads above the load.
            assert!(reasons.iter().all(|w| *w == FRESH_CUT), "{}: the spiral holds the load after the core: {reasons:?}", f.name);
        }
        assert_held(&check_l6(&Ok(r), &c));
    }
}

#[test]
fn k3_offset_rings_as_a_spiral_keep_the_kernel_laws() {
    for (f, c) in spiral_cases() {
        // L7 compares with a recorded output of the old planner: these
        // cases have none (the default stays the old planner). L2 compares
        // the two material sides: only the disc fixture makes both.
        let skip = |l: Law| l == Law::L7 || (l == Law::L2 && f.name != "disc pocket");
        for v in check_all(&kernel(f.load), &c).into_iter().filter(|v| !skip(v.law)) {
            assert!(v.held(), "{}: {v:?}", f.name);
        }
    }
}

#[test]
fn k3_an_island_cuts_the_rings_one_by_one_with_a_named_fallback() {
    let f = fixtures().into_iter().find(|f| f.name == "pocket with an island").unwrap();
    let c = case(&f, LoadControl::constant(f.load, Reach::Rings).unwrap());
    let r = run(&kernel(f.load), &c, Default::default()).unwrap();
    assert_eq!(load_fallbacks(&r), vec![SPIRAL_FALLBACK], "the island is named as a fallback");
    assert!(r.controlled.out().unwrap().set().curves().iter().all(|c| c.closed()), "the rings one by one");
    assert_held(&check_l6(&Ok(r), &c));
}

