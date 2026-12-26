//! The seat check costs a read of the stock: one state of a document is judged
//! once, whoever asks.
//! Provenance: our own fixtures.

use super::*;

use camcraft_app::commands::{CreatePatternFolder, MoveFixture, SetPatternInstanceEnabled};
use camcraft_app::schema::{PatternKind, PatternOrder};
use camcraft_app::seat_check::judgements;

/// The faced job in a right vise with a cut in Setup2.
fn right_job() -> (World, History, String) {
    let (world, mut h) = job(false, Some(AlignPreset::FlipX));
    let cmd = InsertVise::new(&world, &low_vise(12.0).with_opening(53.72), Some("Setup2"), VisePlacement::At(at(0.0, 26.86, 0.0))).expect("vise");
    let name = cmd.name().to_owned();
    h.execute(&world, cmd);
    op(&world, &mut h, "Outline", part(), contour(27.0, 15.0));
    (world, h, name)
}

#[test]
fn one_post_judges_the_document_once() {
    let (world, mut h, vise) = right_job();
    let before = judgements();
    assert!(posting::post_setup_unwritten(&world).is_ok(), "a right job posts");
    assert_eq!(judgements() - before, 1, "one post, one judgement");
    let _ = (posting::verification_gate(&world), seat_check::findings(&world), posting::post_setup_unwritten(&world));
    assert_eq!(judgements() - before, 1, "and the gate, the list and a second post read the same");
    // Each change of the document is judged again, and the old answer is not used.
    h.execute(&world, MoveFixture::new(&world, &vise, at(0.0, 26.86, -2.0)).expect("move"));
    assert!(of(&world, Level::Hold).len() == 1 && judgements() - before == 2, "the vise moved");
    assert!(h.undo(&world) && of(&world, Level::Hold).is_empty(), "and back");
    activate(&world, &mut h, "Setup1");
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 66.0, dy: 53.72, dz: 29.0 }, Location::default()).expect("stock"));
    let asked = judgements();
    let _ = seat_check::findings(&world);
    assert_eq!(judgements() - asked, 1, "the stock changed");
}

/// #9101: the face of Setup1 is in a pattern folder, and Setup2 has its vise and
/// no operation yet. A switch of copy 1 changes the stock under the vise, and no
/// path and no stamp, so the kept answer must not be used.
#[test]
fn a_switched_copy_1_is_judged_again() {
    let (world, mut h) = job(false, Some(AlignPreset::FlipX));
    let row = PatternKind::Linear { dir: [1.0, 0.0, 0.0], count: 2, spacing: 200.0 };
    let folder = CreatePatternFolder::new(&world, &row, PatternOrder::ByTool, &["Top".to_owned()]).expect("folder");
    let key = folder.name().to_owned();
    h.execute(&world, folder);
    vise_on_raw(&world, &mut h, 12.0);
    assert_eq!(of(&world, Level::Hold).len(), 1, "each copy on: the vise is under the raw block");
    for (on, holds) in [(false, 0), (true, 1), (false, 0)] {
        h.execute(&world, SetPatternInstanceEnabled::new(&world, &key, 1, on).expect("copy 1"));
        assert_eq!(of(&world, Level::Hold).len(), holds, "copy 1 on: {on}");
        seat_check::forget();
        assert_eq!(of(&world, Level::Hold).len(), holds, "copy 1 on: {on}, with no kept answer");
    }
}
