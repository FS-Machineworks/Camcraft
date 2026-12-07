//! Pin of #5979: a very large but accepted stock to leave on a small region
//! returns in bounded time (the command door refuses beyond
//! `MAX_STOCK_TO_LEAVE`; the generator must still return for the largest
//! accepted value).
//!
//! Provenance: our own regression for a fuzz finding; no outside source.

use super::*;
use crate::geo2d::Loop;
use crate::machining2d::contour;
use crate::machining2d::Lead;

fn params(stock_to_leave: f64) -> ContourParams {
    ContourParams {
        tool_diameter: 0.1,
        stock_to_leave,
        clearance_z: 20.0,
        retract_z: 15.0,
        top_z: 10.0,
        bottom_z: 0.0,
        stepdown: 5.0,
        feed: 500.0,
        plunge_feed: 100.0,
        climb: true,
        side: Side::Auto,
        lead: Lead::None,
        tolerance: 0.001,
        tab_count: 0,
        tab_width: 0.0,
        tab_height: 0.0,
        entry: crate::entry::Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links: crate::links::Links::PLANAR,
        picks: crate::path_picks::PathPicks::default(),
        stock_footprint: None,
    }
}

fn small_square() -> Region {
    let l = Loop::new(vec![
        Point2::new(0.0, 0.0),
        Point2::new(0.25, 0.0),
        Point2::new(0.25, 0.25),
        Point2::new(0.0, 0.25),
    ]);
    l.and_then(|l| Region::new(vec![l])).expect("square")
}

#[test]
fn a_large_accepted_stock_to_leave_returns_in_bounded_time() {
    let region = small_square();
    let p = params(STOCK_TO_TEST);
    let t = std::time::Instant::now();
    let _ = contour(&region, &p); // Ok or a clean Err; it must return.
    assert!(t.elapsed() < std::time::Duration::from_secs(5), "took {:?}", t.elapsed());
}

/// The command door's bound (`MAX_STOCK_TO_LEAVE_MM` of the app crate).
const STOCK_TO_TEST: f64 = 1000.0;
