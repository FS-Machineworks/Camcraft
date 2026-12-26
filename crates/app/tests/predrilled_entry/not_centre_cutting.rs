//! #1449, the open part read on #6483: a 2D Pocket whose end mill is not
//! centre-cutting goes straight down a hole that a Drill ahead proved
//! open, as a centre-cutting one does. The proof opens the tool's whole
//! disc plus its clearance to the hole's floor, so the plunge cuts no
//! material, and the law's acquit stands the centre descents down.
//!
//! #7469: the old planner is unchanged, and it enters each level's band
//! at the pocket's rim with a straight descent into standing stock. With
//! a proved hole the centre descents stand down, but the rim descents do
//! not; with no drill ahead nothing proves the column open and the helix
//! serves the entry, yet the rim descents still go down into the stock.
//! Either way the law (d4) refuses the program before the post, naming
//! the fault and the place. The correct toolpath (no rim plunges) is the
//! new planner's work - the issue stays open for it.
//!
//! Gate map (#1449): covers camcraft_motion::machining2d (predrilled,
//! descent) through app::operation (the Pocket arm of generate).
//! Provenance: our own fixtures; no vendor material consulted.

use super::super::*;

/// The world of the parent suite with `EM-0400-NC`: the Ø4 end mill of
/// the catalog, not centre-cutting.
fn world_nc() -> (World, History) {
    let (world, mut h) = world();
    let mut tool = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("catalog");
    tool.center_cutting = false;
    h.execute(&world, AddTool::new(&world, "EM-0400-NC", tool).expect("tool"));
    (world, h)
}

#[test]
fn a_proved_hole_permits_the_entry_but_the_rim_plunges_hold_the_post() {
    let (world, mut h) = world_nc();
    // DR-0600 to Z 5: full Ø6 by Z 6.8, far under the floor at Z 12.
    create(&world, &mut h, "D1", "DR-0600", drill(5.0, 3.0));
    generate(&world, &mut h, "D1");
    create(&world, &mut h, "P1", "EM-0400-NC", pocket(true));
    h.execute(&world, GenerateOperation::new(&world, "P1").expect("generate"));
    let e = model::find_by_name(&world, "P1").expect("op");
    let tp = model::toolpath_of(&world, &e).expect("a path");
    let t = &tp.path;
    // #1449's permission holds end to end: the entry down the proved hole
    // is a straight plunge at the centre, and the hole's acquit stands it
    // down - no conviction stands on a centre descent.
    assert_eq!(centre_plunges(t), vec![16.0, FLOOR], "{:?}", t.notes);
    assert!([16.0, FLOOR].iter().all(|&z| first_entry_is_plunge(t, z)), "{:?}", t.notes);
    assert_eq!(helix_moves(t), 0, "no helix where the hole serves: {:?}", t.notes);
    assert!(noted(t, "down the pre-drilled hole at (0.000, 0.000)"), "{:?}", t.notes);
    for w in tp.warnings.iter() {
        if let camcraft_app::verify::Warning::CenterCutPlunge { at } = w {
            let m = t.moves.get(*at).expect("a convicted move exists");
            let centre = [m.from.x, m.from.y, m.to.x, m.to.y].iter().all(|v| v.abs() < 1e-9);
            assert!(!centre, "the centre descent at move {at} stands convicted - the hole's acquit failed: {w:?}");
        }
    }
    // #7469: but the old planner's rim descents (each level's band entry
    // at the pocket's corner) go straight down into standing stock -
    // material the law reads under the tool's disc - and the law holds
    // the post, naming the fault and the place.
    assert!(
        tp.warnings
            .iter()
            .any(|w| matches!(w, camcraft_app::verify::Warning::CenterCutPlunge { .. })),
        "the law convicts the rim descents: {:?}",
        tp.warnings
    );
    let nc = std::env::temp_dir().join(format!("camcraft-predrilled-nc-{}.nc", std::process::id()));
    let err = posting::post_script(&world, &nc, FANUC).expect_err("the law holds the post");
    let _ = std::fs::remove_file(&nc);
    assert!(err.contains("not centre-cutting"), "the refusal names the fault: {err}");
    assert!(err.contains("plunge at"), "the refusal names the place: {err}");
}

#[test]
fn without_the_drill_a_tool_that_is_not_centre_cutting_keeps_the_helix_and_is_refused() {
    // The control: no hole ahead, so nothing opens the column - the helix.
    let (world, mut h) = world_nc();
    create(&world, &mut h, "P1", "EM-0400-NC", pocket(true));
    h.execute(&world, GenerateOperation::new(&world, "P1").expect("generate"));
    let e = model::find_by_name(&world, "P1").expect("op");
    let tp = model::toolpath_of(&world, &e).expect("a path");
    let t = &tp.path;
    // The old planner is unchanged (#7469 scope): the centre is served by
    // the helix, and no straight plunge stands at it.
    assert!(centre_plunges(t).is_empty(), "{:?}", t.notes);
    assert!(helix_moves(t) > 0, "{:?}", t.notes);
    assert!(noted(t, "no drilling operation ahead"), "{:?}", t.notes);
    // #7469: but the straight descents of the entry go down into the
    // standing stock, and the law (d4) refuses the program before the
    // post - the refusal names the fault and the place.
    assert!(
        tp.warnings
            .iter()
            .any(|w| matches!(w, camcraft_app::verify::Warning::CenterCutPlunge { .. })),
        "the law convicts the straight descent: {:?}",
        tp.warnings
    );
    let nc = std::env::temp_dir().join(format!("camcraft-predrilled-nc-{}.nc", std::process::id()));
    let err = posting::post_script(&world, &nc, FANUC).expect_err("the law holds the post");
    let _ = std::fs::remove_file(&nc);
    assert!(err.contains("not centre-cutting"), "the refusal names the fault: {err}");
    assert!(err.contains("plunge at"), "the refusal names the place: {err}");
}
