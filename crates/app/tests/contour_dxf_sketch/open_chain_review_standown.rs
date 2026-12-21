//! #5811/#7858: the app setter of the crossing-law stand-down, pinned at
//! the app level. Unset drawn centre-lines cut without a hold; a sided
//! ride and a crossing closed-ring pair never pass silently.
//! Gate map: app::operation (contour_sketch).
//! Provenance: synthetic ASCII DXF lines; the plus drawing is the issue's own (#5811).

use super::*;
use super::review_avoid::crossing_fixture;
use super::review_direction::{entity_lines, four_mm_tool, placed_world, replace_drawing};
use camcraft_app::verify::Warning;

#[test]
fn unset_crossing_centerlines_cut_both_runs_without_a_crossing_hold() {
    // #5811: the sketch route sets `open_centerline` only where every item
    // is an unsided drawn centre-line, so law (a) stands down and the plus
    // cuts without a hold. The mutation of #7858 finding 2 (the app passing
    // `false` here) would put a `Crossing` warning back into `warns` and
    // turn this test red.
    let (dir, world, mut history, _) = placed_world("review-standown-unset", &[(0.0, 0.0), (40.0, 0.0)]);
    four_mm_tool(&world, &mut history);
    replace_drawing(&world, &entity_lines(&[
        ((0.0, 0.0), (40.0, 0.0)), ((20.0, -20.0), (20.0, 20.0)),
    ]));
    let (_, profile) = sketch::find(&world, "edge").expect("profile");
    let chains: Vec<_> = profile.data.chains().all().map(|chain| chain.id()).collect();
    assert_eq!(chains.len(), 2);
    let mut op = operation_for("edge", chains[0], TOOL, stock_contour_params());
    op.src = SrcRef::Selection(chains.iter().map(|chain| GeoSel {
        entity: "edge".into(), feature: FeatureSel::SketchChain(*chain),
    }).collect());
    let (path, warns) = operation::generate(&world, &op, "Unset crossing centerlines")
        .expect("unset crossing centre-lines must generate");
    // Not vacuous: the plus really cuts both runs, so the two Feed moves
    // cross in XY at the shared depth.
    let feeds: Vec<_> = path.moves.iter().filter(|m| m.kind == MoveKind::Feed).collect();
    let horizontal = feeds.iter().any(|m| m.from.y.abs() < 1e-6 && m.to.y.abs() < 1e-6
        && (m.to.x - m.from.x).abs() > 10.0);
    let vertical = feeds.iter().any(|m| (m.from.x - 20.0).abs() < 1e-6 && (m.to.x - 20.0).abs() < 1e-6
        && (m.to.y - m.from.y).abs() > 10.0);
    assert!(horizontal && vertical, "the plus must cut both runs: {feeds:?}");
    let held: Vec<_> = warns.iter().filter(|w| matches!(w, Warning::Crossing { .. })).collect();
    assert!(held.is_empty(), "the crossing law stands down for unset centre-lines (#5811), held by {warns:?}");
    std::fs::remove_dir_all(dir).expect("remove fixture");
}

#[test]
fn sided_crossing_centerlines_refuse_at_the_wall_check() {
    // #7858 finding 1: an item with a side is an offset ride beside a wall,
    // not a drawn centre-line; the stand-down never covers it. Two Left-
    // sided crossing rides refuse at the sided wall check before verify,
    // and the refusal names both chains.
    let (dir, world, _, chains, _) = crossing_fixture("review-standown-sided");
    let entity = model::find_by_name(&world, "Cut").expect("Cut");
    let op = model::operation_of(&world, &entity).expect("operation");
    let error = operation::generate(&world, &op, "Sided crossing rides")
        .expect_err("sided crossing rides must refuse").to_string();
    assert!(error.contains("wall") && (error.contains("clear") || error.contains("enters")), "{error}");
    assert!(chains.iter().all(|chain| error.contains(&label(&world, "edge", *chain))), "both chains: {error}");
    std::fs::remove_dir_all(dir).expect("remove fixture");
}

#[test]
fn crossing_closed_rings_refuse_by_name() {
    // #5811: the stand-down is for open centre-line runs only. Two closed
    // rings that cross form a region profile, not centre-lines: law (a)
    // stays in force and the pair never passes silently. The review of
    // #7858 allowed either shape - "crossing is still raised or the op is
    // refused". The observed shape is the refusal: the region builder
    // cannot read inside vs outside of a crossing ring pair, so the
    // chaining law refuses the op by name, at the crossing point, and
    // names the remedy (a per-chain side override). This test pins that
    // refusal, not the warning: the crossing is reported before verify
    // can raise it.
    let (dir, world, mut history, _) = placed_world("review-standown-rings", &[(0.0, 0.0), (40.0, 0.0)]);
    four_mm_tool(&world, &mut history);
    replace_drawing(&world, &entity_lines(&[
        ((0.0, 0.0), (20.0, 0.0)), ((20.0, 0.0), (20.0, 20.0)),
        ((20.0, 20.0), (0.0, 20.0)), ((0.0, 20.0), (0.0, 0.0)),
        ((10.0, -10.0), (30.0, -10.0)), ((30.0, -10.0), (30.0, 10.0)),
        ((30.0, 10.0), (10.0, 10.0)), ((10.0, 10.0), (10.0, -10.0)),
    ]));
    let (_, profile) = sketch::find(&world, "edge").expect("profile");
    let chains: Vec<_> = profile.data.chains().all().map(|chain| chain.id()).collect();
    assert!(!chains.is_empty(), "the two rings must read as chains");
    let mut op = operation_for("edge", chains[0], TOOL, stock_contour_params());
    op.src = SrcRef::Selection(chains.iter().map(|chain| GeoSel {
        entity: "edge".into(), feature: FeatureSel::SketchChain(*chain),
    }).collect());
    let error = operation::generate(&world, &op, "Crossing closed rings")
        .expect_err("a crossing closed-ring pair must not pass silently")
        .to_string();
    // The refusal names the crossing and the remedy, by the chaining law.
    assert!(error.contains("crosses or touches"), "the refusal must name the crossing: {error}");
    assert!(error.contains("side override"), "the refusal must name the remedy: {error}");
    std::fs::remove_dir_all(dir).expect("remove fixture");
}