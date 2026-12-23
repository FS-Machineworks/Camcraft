//! Pins for #7775: the V2 2D Contour of the outside of the picked walls.
//! Provenance: our own tests, over the helpers of the contour tests.

use super::*;

/// The least radius of the tool centre of the roughing round the part.
const CLEARED: f64 = R_WALL + R_TOOL + 0.2;

/// The round part, its square stock, and the rings that roughed round it.
fn round_part() -> (Region, Region, WallPass) {
    let square = [(-40.0, -40.0), (40.0, -40.0), (40.0, 40.0), (-40.0, 40.0)].map(|(x, y)| Point2::new(x, y));
    let stock = Region::new(vec![Loop::new(square.to_vec()).expect("loop")]).expect("stock");
    let rough = WallPass { moves: [CLEARED, 28.0, 33.0, 38.0].iter().flat_map(|&r| ring(r, -5.0, N + 1)).collect(), leave: 0.2 };
    (walls(), stock, rough)
}

/// #7775: an outside contour of a round part in a square stock, roughed
/// by rings round it to the stock to leave: one clockwise lap (climb with
/// M3) on each level, at the tool radius from the wall all round.
#[test]
fn a_roughed_round_part_gets_a_clockwise_lap_round_it_on_each_level() {
    let cp = ContourParams { stepdown: 2.5, side: Side::Outside, ..params() };
    let (walls, stock, rough) = round_part();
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

/// #7775 with the entries of #8183: a helix and a ramp into an outside
/// contour descend only in the rings that the roughing cleared round the
/// part, and nothing plunges below the top of the stock.
#[test]
fn a_helix_and_a_ramp_enter_an_outside_contour_in_the_cleared_rings() {
    let (walls, stock, rough) = round_part();
    for entry in [Entry3D::Helix, Entry3D::Ramp] {
        let cp = ContourParams { side: Side::Outside, entry, ..params() };
        let path = contour_v2(&cp, ContourJob { walls: &walls, stock: Some(&stock), passes: std::slice::from_ref(&rough) }).unwrap_or_else(|e| panic!("{entry:?}: {e}"));
        let down: Vec<&Move> = path.moves.iter().filter(|m| m.kind == MoveKind::Feed && m.to.z < m.from.z - 1e-9).collect();
        assert!(down.iter().any(|m| (m.to.z + 5.0).abs() < 1e-9), "{entry:?}: a descent reaches the floor");
        for m in down {
            for q in [m.from, m.to] {
                let r = q.x.hypot(q.y);
                assert!((CLEARED - 0.01..=38.01).contains(&r), "{entry:?}: an entry move off the cleared rings at {r}: {m:?}");
            }
        }
        assert!(path.moves.iter().all(|m| !matches!(m.kind, MoveKind::Rapid | MoveKind::Plunge) || m.to.z >= cp.top_z - 1e-9), "{entry:?}: no plunge or rapid below the top");
    }
}

/// #7775: only a cut between the part and the stock outline proves the wall
/// roughed: a pass inside the part and a pass past the stock do not count.
#[test]
fn a_pass_inside_the_part_or_past_the_stock_roughs_no_outside_wall() {
    let (walls, stock, _) = round_part();
    let cp = ContourParams { side: Side::Outside, ..params() };
    for r in [R_WALL - 5.0, 60.0] {
        let pass = WallPass { moves: ring(r, -5.0, N + 1).into_iter().collect(), leave: 0.2 };
        let e = contour_v2(&cp, ContourJob { walls: &walls, stock: Some(&stock), passes: &[pass] }).expect_err("not roughed").to_string();
        assert!(e.contains(V2_NOT_ROUGHED) && e.contains("no earlier operation"), "ring {r}: {e}");
        assert!(e.contains("DEBUGGING V2 PATHS"), "it names the switch: {e}");
    }
}
