//! #8412, review of #8431: the review of a turned pattern folder counts only
//! while the program shows the copies.
//! Provenance: the probes of the reviews, over the plate of the parent suite.
use super::turn_pattern::{PITCH, assert_held, notes, patterned, regroup};
use super::*;
use camcraft_app::commands::turn_places::DIRECTION;
use camcraft_app::commands::{
    CreateSetup, EditPatternFolder, MarkOperationReviewed, PasteOperation, PatternEdit, SetOperationSetup,
    SetPatternInstanceEnabled,
};
use camcraft_app::schema::PatternKind;

/// A review while the program does not show the copies is refused, and the
/// note stays. It cleared the folder, and the copy that came back after it
/// posted at X40 Y-20 with no note.
#[test]
fn a_review_that_no_copy_shows_is_refused() {
    let off = |world: &World, h: &mut History, folder: &str, what: &str, off: bool| match what {
        "copy" => h.execute(world, SetPatternInstanceEnabled::new(world, folder, 2, !off).expect("copy 2")),
        "folder" => {
            let edit = PatternEdit { suppressed: Some(off), ..Default::default() };
            h.execute(world, EditPatternFolder::new(world, folder, &edit).expect("the folder"));
        }
        "operation" => h.execute(world, EditOperationParams::with_suppressed(world, "Cut", off).expect("the operation")),
        _ => h.execute(world, SetOperationSetup::new(world, "Cut", Some(if off { "Setup2" } else { "Setup1" })).expect("the setup")),
    };
    let turn = |world: &World, h: &mut History| h.execute(world, AlignPartToSetup::angles(world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    for (what, before) in [("copy", true), ("copy", false), ("folder", true), ("folder", false), ("operation", true), ("operation", false), ("setup", false)] {
        let (world, mut h, folder) = patterned(2);
        if before {
            off(&world, &mut h, &folder, what, true);
            turn(&world, &mut h);
        } else {
            turn(&world, &mut h);
            if what == "setup" {
                h.execute(&world, CreateSetup::new(&world, None, Some("Setup1")).expect("Setup2 as Setup1"));
            }
            off(&world, &mut h, &folder, what, true);
        }
        let Err(why) = MarkOperationReviewed::new(&world, "Cut") else { panic!("{what}, {before}: reviewed with no copy") };
        assert!(why.to_string().contains("does not show the copies"), "{what}: {why}");
        off(&world, &mut h, &folder, what, false);
        assert_held(&world, &mut h, &format!("{what} is back, off before the turn: {before}"));
        h.execute(&world, MarkOperationReviewed::new(&world, "Cut").expect("the copies are there"));
        assert!(notes(&world, &folder).is_empty(), "{what}: one review with all the copies is enough");
    }
}

/// A grid with one direction off, and an operation that joins the folder
/// while its first member is in a different setup.
#[test]
fn a_grid_row_that_is_off_and_a_new_member_do_not_get_past_the_review() {
    let (world, mut h, folder) = patterned(2);
    let grid = PatternKind::Grid { dir1: [1.0, 0.0, 0.0], count1: 2, spacing1: PITCH, dir2: [0.0, 1.0, 0.0], count2: 2, spacing2: PITCH };
    h.execute(&world, EditPatternFolder::new(&world, &folder, &PatternEdit { kind: Some(grid), ..Default::default() }).expect("a grid"));
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    // Copy 3 is the only one along the second direction alone.
    h.execute(&world, SetPatternInstanceEnabled::new(&world, &folder, 3, false).expect("off"));
    assert!(MarkOperationReviewed::new(&world, "Cut").is_err(), "copy 4 shows the sum of the two directions only");
    h.execute(&world, SetPatternInstanceEnabled::new(&world, &folder, 3, true).expect("on"));
    h.execute(&world, SetPatternInstanceEnabled::new(&world, &folder, 4, false).expect("off"));
    MarkOperationReviewed::new(&world, "Cut").expect("copies 2 and 3 show the two directions");

    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup2"));
    h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("out"));
    assert!(MarkOperationReviewed::new(&world, "Cut").is_err(), "no program shows its copies there");
    let op = model::operation_of(&world, &model::find_by_name(&world, "Cut").unwrap()).unwrap();
    let op = camcraft_app::schema::Operation { setup: Some("Setup1".into()), ..op };
    h.execute(&world, PasteOperation::new(&world, "B", op, Vec::new()).expect("paste"));
    regroup(&world, &mut h, &folder, &["B"]);
    assert_eq!(notes(&world, "B"), [DIRECTION]);
}
