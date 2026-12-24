//! #8412, review 2 of #8431: a turn carries copy 1 of a pattern folder and
//! not the direction of the copies. The simulation judges copy 1 only, so
//! the post waits until the user states the direction or confirms it.
//! Provenance: the probe of the review, over the plate of the parent suite.
use super::turn::{drill_holes, upright_drill};
use super::*;
use camcraft_app::commands::turn_places::{DIRECTION, Places};
use camcraft_app::commands::{
    CreatePatternFolder, CreateSetup, EditPatternFolder, MarkOperationReviewed, MoveModel, PasteOperation, PatternEdit,
    SetOperationSetup, SetPatternInstanceEnabled, SetPatternMembers,
};
use camcraft_app::operation::{FeatureSel, GeoSel};
use camcraft_app::schema::{PatternKind, PatternOrder};

const PITCH: f64 = 2.0 * CELL;
const MILL: &str = "EM-0600-4FL";

fn row(dir: [f64; 3], count: u32) -> PatternKind {
    PatternKind::Linear { dir, count, spacing: PITCH }
}

/// A Drill on the hole at X-20 only. The second hole is copy 2.
fn patterned(count: u32) -> (World, History, String) {
    let (world, mut h) = upright_drill();
    let entity = model::find_by_name(&world, "Cut").unwrap();
    let mut op = model::operation_of(&world, &entity).unwrap();
    let OpParams::Drill { holes, .. } = &mut op.params else { panic!("expected Drill") };
    holes.retain(|q| q.xy.x < 0.0);
    assert_eq!(holes.len(), 1);
    h.execute(&world, EditOperationParams::new(&world, "Cut", op.params).unwrap());
    let folder = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], count), PatternOrder::ByTool, &["Cut".into()]).expect("folder");
    let key = folder.name().to_owned();
    h.execute(&world, folder);
    (world, h, key)
}

fn notes(world: &World, op: &str) -> Vec<String> {
    model::operation_meta_of(world, &model::find_by_name(world, op).expect("the operation")).needs_review
}

fn post(world: &World, h: &mut History) -> Result<String, String> {
    h.execute(world, GenerateOperation::new(world, "Cut").expect("copy 1 generates"));
    posting::post_setup_unwritten(world).map(|p| p.program).map_err(|e| e.to_string())
}

fn assert_held(world: &World, h: &mut History, what: &str) {
    assert_eq!(notes(world, "Cut"), [DIRECTION], "{what}");
    let why = post(world, h).expect_err("the copies are not on the part");
    assert!(why.contains("direction of the pattern"), "{what}: {why}");
}

/// The two turns of the review. Both posted a hole beside the part.
#[test]
fn a_turn_of_a_patterned_drill_holds_the_post_until_the_direction_is_checked() {
    for angles in [[0.0, 0.0, 90.0], [0.0, 180.0, 0.0]] {
        let (world, mut h, _) = patterned(2);
        post(&world, &mut h).expect("the two holes of the part");
        h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", angles).expect("turn"));
        assert_held(&world, &mut h, &format!("{angles:?}"));
        h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 45.0]).expect("another turn"));
        assert_eq!(notes(&world, "Cut"), [DIRECTION], "one note for each member");
        assert!(h.undo(&world) && h.undo(&world) && h.undo(&world), "the turn, the path and the first turn");
        assert!(notes(&world, "Cut").is_empty(), "undo removes the hold");
        post(&world, &mut h).expect("as before the turn");
    }
}

/// The new direction is the answer: the two holes post, with no more word.
/// A new count is not an answer. Undo returns the note with the direction.
#[test]
fn a_new_direction_settles_the_note_and_a_new_count_does_not() {
    let (world, mut h, folder) = patterned(2);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    let at = drill_holes(&world)[0].xy;
    assert!(at.x.abs() < 1e-5 && (at.y + CELL).abs() < 1e-5, "copy 1 is on its hole: {at:?}");
    let edit = |kind| PatternEdit { kind: Some(kind), ..Default::default() };
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(row([1.0, 0.0, 0.0], 3))).expect("a new count"));
    assert_eq!(notes(&world, "Cut"), [DIRECTION]);
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(row([0.0, 1.0, 0.0], 2))).expect("a new direction"));
    assert!(notes(&world, "Cut").is_empty());
    post(&world, &mut h).expect("both holes of the turned part");
    assert!(h.undo(&world) && h.undo(&world), "the path and the direction");
    assert_eq!(notes(&world, "Cut"), [DIRECTION]);
}

/// Whole parts on the table keep their pitch: the user confirms that.
#[test]
fn the_user_can_confirm_the_direction() {
    let (world, mut h, _) = patterned(2);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 180.0]).expect("turn"));
    assert_held(&world, &mut h, "half a turn");
    h.execute(&world, MarkOperationReviewed::new(&world, "Cut").expect("a note, not a refusal"));
    assert!(notes(&world, "Cut").is_empty());
}

#[test]
fn a_move_with_no_turn_and_a_single_copy_ask_nothing() {
    let shift = Location { pos: Point3::new(4.0, 1.0, 0.0), ..Default::default() };
    let (world, mut h, _) = patterned(2);
    h.execute(&world, MoveModel::new(&world, "part", shift).expect("move"));
    assert!(notes(&world, "Cut").is_empty(), "the copies move with copy 1");
    let (world, mut h, _) = patterned(1);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    assert!(notes(&world, "Cut").is_empty(), "one copy is the member itself");
}

/// A copy that is off during the turn can be switched on after it.
#[test]
fn a_copy_that_was_off_during_the_turn_is_held_too() {
    let (world, mut h, folder) = patterned(2);
    h.execute(&world, SetPatternInstanceEnabled::new(&world, &folder, 2, false).expect("off"));
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    h.execute(&world, SetPatternInstanceEnabled::new(&world, &folder, 2, true).expect("on"));
    assert_held(&world, &mut h, "copy 2 is on again");
}

/// A member that goes out of its setup and comes back after a turn there
/// turns against the direction of its folder.
#[test]
fn a_member_that_comes_back_to_a_turned_setup_is_held() {
    let (world, mut h, _) = patterned(2);
    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup2"));
    h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("out"));
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    assert!(notes(&world, "Cut").is_empty(), "Setup2 did not turn");
    h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup1")).expect("back"));
    assert_eq!(notes(&world, "Cut"), [DIRECTION]);
}

/// A member with no stored place cuts the turned part too, and its copies
/// have the same direction. On faces of two parts, a turn of one part says
/// so with the note; it is not refused for places that the member has not.
#[test]
fn a_member_with_no_stored_place_is_held_and_a_saved_file_keeps_the_note() {
    let (world, mut h, _) = patterned(2);
    let plug = moved(target(), Point3::new(200.0, 0.0, 0.0), [0.0, 0.0, 0.0, 1.0]);
    h.execute(&world, ImportModel::from_mesh("other", Mesh::from_facets(plug)));
    let mill = catalog().into_iter().find(|(n, _)| *n == MILL).map(|(_, t)| t).expect("tool");
    h.execute(&world, AddTool::new(&world, MILL, mill).expect("add tool"));
    let face = |part: &str| GeoSel { entity: part.into(), feature: FeatureSel::Face(0) };
    let (one, two) = (SrcRef::Entity("part".into()), SrcRef::Selection(vec![face("part"), face("other")]));
    for (name, src) in [("One", one), ("Two", two)] {
        h.execute(&world, CreateOperation::new(&world, name, MILL, src, contour_params()).expect("a contour"));
        let made = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], 2), PatternOrder::ByTool, &[name.into()]);
        h.execute(&world, made.expect("folder"));
    }
    let q = setup_align::rotation_from_angles([0.0, 0.0, 90.0]).expect("turn");
    h.execute(&world, MoveModel::new(&world, "part", Location { rot: q, ..Default::default() }).expect("turn of the part itself"));
    let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let path = dir.path().join("pattern.camproj");
    camcraft_app::project::save(&world, &path).unwrap();
    let reopened = new_world();
    camcraft_app::project::load(&reopened, &path).unwrap();
    for w in [&world, &reopened] {
        for op in ["Cut", "One", "Two"] {
            assert_eq!(notes(w, op), [DIRECTION], "{op}");
        }
    }
}

fn regroup(world: &World, h: &mut History, folder: &str, members: &[&str]) {
    let members: Vec<String> = members.iter().map(|m| (*m).to_owned()).collect();
    h.execute(world, SetPatternMembers::new(world, folder, &members).expect("the members"));
}

/// The folder remembers the turn, so a member that was out of it during the
/// turn is held when it comes back. Without that, the post had the second
/// hole at X40 Y-20 after a quarter turn, and at X60 after half a turn.
#[test]
fn a_member_that_was_out_of_the_folder_during_the_turn_is_held_when_it_is_back() {
    let turns = [([0.0, 0.0, 90.0], [0.0, -CELL]), ([0.0, 0.0, 180.0], [CELL, 0.0]), ([0.0, 180.0, 0.0], [CELL, 0.0])];
    for (by_part, (q, hole)) in turns.into_iter().flat_map(|t| [(false, t), (true, t)]) {
        let (world, mut h, folder) = patterned(2);
        regroup(&world, &mut h, &folder, &[]);
        if by_part {
            let rot = setup_align::rotation_from_angles(q).expect("turn");
            h.execute(&world, MoveModel::new(&world, "part", Location { rot, ..Default::default() }).expect("turn of the part"));
        } else {
            h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", q).expect("turn of the setup"));
        }
        let at = drill_holes(&world)[0].xy;
        assert!((at.x - hole[0]).abs() < 1e-5 && (at.y - hole[1]).abs() < 1e-5, "{q:?}: copy 1 goes with the part: {at:?}");
        assert!(!notes(&world, "Cut").iter().any(|n| n == DIRECTION), "no copies: nothing to ask");
        let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let path = dir.path().join("turned.camproj");
        camcraft_app::project::save(&world, &path).unwrap();
        let reopened = new_world();
        camcraft_app::project::load(&reopened, &path).unwrap();
        for (w, h) in [(&world, &mut h), (&reopened, &mut History::default())] {
            regroup(w, h, &folder, &["Cut"]);
            assert_held(w, h, &format!("back in the folder, {q:?}, by_part {by_part}"));
            assert!(h.undo(w) && h.undo(w), "the path and the members");
            assert!(!notes(w, "Cut").iter().any(|n| n == DIRECTION), "undo removes the note");
        }
        assert!(h.undo(&world), "the turn");
        regroup(&world, &mut h, &folder, &["Cut"]);
        assert!(notes(&world, "Cut").is_empty(), "undo of the turn: the direction is right again");
        post(&world, &mut h).expect("the two holes of the part");
    }
}

/// A folder of one copy asks nothing at the turn. Its second copy does.
#[test]
fn a_copy_that_is_added_after_the_turn_in_the_old_direction_is_held() {
    let edit = |kind| PatternEdit { kind: Some(kind), ..Default::default() };
    let (world, mut h, folder) = patterned(1);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    assert!(notes(&world, "Cut").is_empty());
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(row([1.0, 0.0, 0.0], 2))).expect("copy 2"));
    assert_held(&world, &mut h, "copy 2 in the old direction");
    h.execute(&world, MarkOperationReviewed::new(&world, "Cut").expect("confirmed"));
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(row([1.0, 0.0, 0.0], 3))).expect("copy 3"));
    assert!(notes(&world, "Cut").is_empty(), "the user confirmed this direction");
}

/// Each direction that makes copies needs its answer. The folder forgets the
/// turn when no old direction is left.
#[test]
fn a_new_direction_of_one_row_does_not_answer_for_the_other() {
    let edit = |kind| PatternEdit { kind: Some(kind), ..Default::default() };
    let grid = |dir1, dir2| PatternKind::Grid { dir1, count1: 2, spacing1: PITCH, dir2, count2: 2, spacing2: PITCH };
    let (x, y, back) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]);
    let (world, mut h, folder) = patterned(2);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 90.0]).expect("turn"));
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(grid(x, y))).expect("a second row"));
    assert_eq!(notes(&world, "Cut"), [DIRECTION], "the first row has the old direction");
    h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(grid(y, back))).expect("both"));
    assert!(notes(&world, "Cut").is_empty());
    regroup(&world, &mut h, &folder, &[]);
    regroup(&world, &mut h, &folder, &["Cut"]);
    assert!(notes(&world, "Cut").is_empty(), "the folder is settled");
}

/// A copy of the operation from before the turn goes into the folder.
#[test]
fn an_operation_that_is_pasted_into_the_folder_after_the_turn_is_held() {
    let (world, mut h, folder) = patterned(2);
    let mut op = model::operation_of(&world, &model::find_by_name(&world, "Cut").unwrap()).unwrap();
    let places = Places::copy(&world, &op);
    h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, 180.0]).expect("turn"));
    let mut carried = Vec::new();
    places.place(&world, "Pasted", &mut op, &mut carried).expect("the places follow the part");
    h.execute(&world, PasteOperation::new(&world, "Pasted", op, carried).expect("paste"));
    assert!(notes(&world, "Pasted").is_empty(), "not in the folder yet");
    regroup(&world, &mut h, &folder, &["Pasted"]);
    assert_eq!(notes(&world, "Pasted"), [DIRECTION]);
}

/// The two rows of the pre-check of #8431: a direction that stays keeps the
/// note. They posted a copy at X40 Y-20 and at X25.858 Y-14.142.
#[test]
fn a_direction_that_stays_in_a_new_grid_keeps_the_note() {
    let edit = |kind| PatternEdit { kind: Some(kind), ..Default::default() };
    let grid = |count2, dir2| PatternKind::Grid { dir1: [1.0, 0.0, 0.0], count1: 2, spacing1: PITCH, dir2, count2, spacing2: PITCH };
    let (y, slant) = ([0.0, 1.0, 0.0], [-1.0, 1.0, 0.0]);
    for (before, angle, after) in [(row([1.0, 0.0, 0.0], 2), 90.0, grid(1, y)), (grid(2, y), 45.0, grid(2, slant))] {
        let (world, mut h, folder) = patterned(1);
        h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(before)).expect("before the turn"));
        assert!(notes(&world, "Cut").is_empty());
        h.execute(&world, AlignPartToSetup::angles(&world, "Setup1", [0.0, 0.0, angle]).expect("turn"));
        h.execute(&world, EditPatternFolder::new(&world, &folder, &edit(after)).expect("one direction stays"));
        assert_held(&world, &mut h, &format!("{angle} degrees"));
    }
}

/// The folder has only a member of another part when the part turns.
#[test]
fn a_folder_with_a_member_of_another_part_remembers_the_turn() {
    let (world, mut h, folder) = patterned(2);
    let plug = moved(target(), Point3::new(200.0, 0.0, 0.0), [0.0, 0.0, 0.0, 1.0]);
    h.execute(&world, ImportModel::from_mesh("other", Mesh::from_facets(plug)));
    let mill = catalog().into_iter().find(|(n, _)| *n == MILL).map(|(_, t)| t).expect("tool");
    h.execute(&world, AddTool::new(&world, MILL, mill).expect("add tool"));
    h.execute(&world, CreateOperation::new(&world, "Other", MILL, SrcRef::Entity("other".into()), contour_params()).expect("a contour"));
    regroup(&world, &mut h, &folder, &["Other"]);
    let rot = setup_align::rotation_from_angles([0.0, 0.0, 90.0]).expect("turn");
    h.execute(&world, MoveModel::new(&world, "part", Location { rot, ..Default::default() }).expect("turn of the first part"));
    assert!(notes(&world, "Other").is_empty(), "the other part did not turn");
    regroup(&world, &mut h, &folder, &["Other", "Cut"]);
    assert_eq!(notes(&world, "Cut"), [DIRECTION]);
    assert!(notes(&world, "Other").is_empty());
}
