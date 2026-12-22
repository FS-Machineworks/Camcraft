//! Pins for #7775: the V2 2D Contour of the outside of the picked walls,
//! and conventional milling.
//! Provenance: our own tests, over the helpers of the contour tests.

use super::*;

/// #7775: an outside contour of a round part in a square stock, roughed
/// by rings round it to the stock to leave: one clockwise lap (climb with
/// M3) on each level, at the tool radius from the wall all round.
#[test]
fn a_roughed_round_part_gets_a_clockwise_lap_round_it_on_each_level() {
    let cp = ContourParams { stepdown: 2.5, side: Side::Outside, ..params() };
    let stock = Region::new(vec![Loop::new([(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)].map(|(x, y)| Point2::new(x, y)).to_vec()).expect("loop")]).expect("stock");
    let inner = R_WALL + R_TOOL + 0.2;
    let rough = WallPass { moves: [inner, 28.0, 33.0, 38.0].iter().flat_map(|&r| ring(r, -5.0, N + 1)).collect(), leave: 0.2 };
    let walls = walls();
    let path = contour_v2(&cp, ContourJob { walls: &walls, stock: Some(&stock), passes: &[rough] }).expect("roughed round");
    for z in [-2.5, -5.0] {
        let pts = cut_points(&path, z);
        let near = pts.iter().map(|p| p.x.hypot(p.y)).fold(f64::INFINITY, f64::min);
        assert!(near >= R_WALL + R_TOOL - 0.005, "no gouge: the tool centre comes to {near}");
        for k in 0..72 {
            let a = std::f64::consts::TAU * f64::from(k) / 72.0;
            let wall = Point2::new(R_WALL * a.cos(), R_WALL * a.sin());
            let gap = pts.iter().map(|p| (p.x - wall.x).hypot(p.y - wall.y)).fold(f64::INFINITY, f64::min);
            assert!(gap <= R_TOOL + 0.01, "rest at {k}: {gap}");
        }
        let lap: Vec<&Point2> = pts.iter().filter(|p| (p.x.hypot(p.y) - (R_WALL + R_TOOL)).abs() <= 0.01).collect();
        let turn: f64 = lap.windows(2).map(|w| w[0].x * w[1].y - w[0].y * w[1].x).sum();
        assert!(turn < 0.0, "clockwise round the part: {turn}");
    }
}

/// #7775: conventional milling laps the wall the other way round: inside
/// the pocket clockwise, round the part counter-clockwise; no gouge.
#[test]
fn a_conventional_contour_laps_each_wall_the_other_way_round() {
    let walls = walls();
    let turn_at = |path: &Toolpath, ring_r: f64| -> f64 {
        let pts = cut_points(path, -5.0);
        let lap: Vec<&Point2> = pts.iter().filter(|p| (p.x.hypot(p.y) - ring_r).abs() <= 0.01).collect();
        lap.windows(2).map(|w| w[0].x * w[1].y - w[0].y * w[1].x).sum()
    };
    let cp = ContourParams { climb: false, ..params() };
    let path = contour_v2(&cp, inside(&walls, &[roughing(0.2, -5.0)])).expect("conventional inside");
    assert!(cut_points(&path, -5.0).iter().all(|p| p.x.hypot(p.y) <= R_WALL - R_TOOL + 0.005), "no gouge");
    assert!(turn_at(&path, R_WALL - R_TOOL) < 0.0, "clockwise inside the pocket");

    let cp = ContourParams { climb: false, stepdown: 5.0, side: Side::Outside, ..params() };
    let stock = Region::new(vec![Loop::new([(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)].map(|(x, y)| Point2::new(x, y)).to_vec()).expect("loop")]).expect("stock");
    let rough = WallPass { moves: [R_WALL + R_TOOL + 0.2, 28.0, 33.0, 38.0].iter().flat_map(|&r| ring(r, -5.0, N + 1)).collect(), leave: 0.2 };
    let path = contour_v2(&cp, ContourJob { walls: &walls, stock: Some(&stock), passes: &[rough] }).expect("conventional round");
    assert!(cut_points(&path, -5.0).iter().all(|p| p.x.hypot(p.y) >= R_WALL + R_TOOL - 0.005), "no gouge");
    assert!(turn_at(&path, R_WALL + R_TOOL) > 0.0, "counter-clockwise round the part");
}
