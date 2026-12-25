//! #8880: the clipboard keeps the places of an operation, but the part can
//! get another shape before the paste: another document, or an update of the
//! model. The part lies as before then, so no turn is seen. The paste holds
//! the post until the user has checked the places.
//! Provenance: the reproduction in the issue, over the plate of the parent
//! suite.
use super::turn::{drill_holes, upright_drill};
use super::*;
use camcraft_app::commands::turn_places::{Places, SHAPE, review_notes};
use camcraft_app::commands::{CreateSetup, MarkOperationReviewed, PasteOperation, SetOperationSetup, UpdateModel};
use camcraft_app::schema::Operation;

/// The plate with its shape turned by -90 degrees about Z, and half as wide:
/// X-10 to X10, with the holes at Y-20 and Y20. The part has no turn of its
/// own. The old holes at X-20 and X20 are beside it, so no gouge check stops
/// them.
fn other_shape() -> Mesh {
    let rot = setup_align::rotation_from_angles([0.0, 0.0, -90.0]).expect("turn");
    let half = |p: Point3| Point3::new(p.x * 0.5, p.y, p.z);
    let turned = moved(target(), Point3::new(0.0, 0.0, 0.0), rot);
    Mesh::from_facets(turned.into_iter().map(|t| Triangle::new(half(t.a), half(t.b), half(t.c))).collect())
}

/// A copy of the Drill on the two holes of the plate, cut from `src`.
fn copied(world: &World, src: &SrcRef) -> (Operation, Places) {
    let mut op = model::operation_of(world, &model::find_by_name(world, "Cut").expect("Cut")).expect("an operation");
    assert_eq!(drill_holes(world).len(), 2);
    op.src = src.clone();
    let places = Places::copy(world, &op);
    (op, places)
}

fn paste(world: &World, h: &mut History, (mut op, places): (Operation, Places), mut notes: Vec<String>) -> Vec<String> {
    places.place(world, "Pasted", &mut op, &mut notes).expect("the paste is not refused");
    h.execute(world, PasteOperation::new(world, "Pasted", op, notes).expect("paste"));
    review_notes(world, &model::find_by_name(world, "Pasted").expect("the copy"))
}

fn post(world: &World, h: &mut History) -> Result<String, String> {
    let cut = GenerateOperation::new(world, "Pasted").map_err(|e| e.to_string())?;
    h.execute(world, cut);
    posting::post_setup_unwritten(world).map(|p| p.program).map_err(|e| e.to_string())
}

fn assert_held(world: &World, h: &mut History, notes: &[String], what: &str) {
    if notes != [SHAPE] {
        panic!("{what}: the notes are {notes:?}, and the post gives {:?}", post(world, h));
    }
    let why = post(world, h).expect_err("the old places are not on this part");
    assert!(why.contains("another shape"), "{what}: {why}");
}

fn sources() -> [SrcRef; 2] {
    [SrcRef::Entity("part".into()), SrcRef::Stock]
}

/// A document with the plate, with or without the other shape, and no
/// operation.
fn second(other: bool) -> (World, History) {
    let (world, mut h) = document(Case::Baked, "DR-0600");
    if other {
        h.execute(&world, UpdateModel::new(&world, "part", other_shape()).expect("the other shape"));
    }
    (world, h)
}

fn into_another_document(src: &SrcRef) {
    let clip = copied(&upright_drill().0, src);
    let (world, mut h) = second(true);
    let notes = paste(&world, &mut h, clip, Vec::new());
    assert_held(&world, &mut h, &notes, &format!("{src:?}"));
}

#[test]
fn a_part_operation_pasted_into_a_document_with_another_part_holds_the_post() {
    into_another_document(&sources()[0]);
}

#[test]
fn a_stock_operation_pasted_into_a_document_with_another_part_holds_the_post() {
    into_another_document(&sources()[1]);
}

fn after_an_update(src: &SrcRef) {
    let (world, mut h) = upright_drill();
    let clip = copied(&world, src);
    h.execute(&world, UpdateModel::new(&world, "part", other_shape()).expect("update"));
    h.execute(&world, camcraft_app::commands::DeleteOperation::new(&world, "Cut").expect("only the copy posts"));
    let notes = paste(&world, &mut h, clip, Vec::new());
    assert_held(&world, &mut h, &notes, &format!("{src:?}"));
    h.execute(&world, MarkOperationReviewed::new(&world, "Pasted").expect("the user can confirm"));
    assert!(review_notes(&world, &model::find_by_name(&world, "Pasted").unwrap()).is_empty());
}

#[test]
fn a_part_operation_pasted_after_an_update_of_the_model_holds_the_post() {
    after_an_update(&sources()[0]);
}

#[test]
fn a_stock_operation_pasted_after_an_update_of_the_model_holds_the_post() {
    after_an_update(&sources()[1]);
}

/// The controls: the same part asks nothing, and the program is as before.
#[test]
fn a_paste_onto_the_same_part_asks_nothing_and_posts() {
    for src in sources() {
        let (world, mut h) = upright_drill();
        let clip = copied(&world, &src);
        let (next, mut n) = second(false);
        assert!(paste(&next, &mut n, clip.clone(), Vec::new()).is_empty(), "{src:?}: the same part in another document");
        let nc = post(&next, &mut n).expect("both holes are there");
        assert!(nc.contains("X-20.") && nc.contains("X20."), "{nc}");

        h.execute(&world, UpdateModel::new(&world, "part", other_shape()).expect("update"));
        assert!(h.undo(&world), "the first shape is back");
        assert!(paste(&world, &mut h, clip, Vec::new()).is_empty(), "{src:?}: undo of the update");
    }
}

/// A new part beside the first does not change the first.
#[test]
fn another_part_beside_the_first_asks_nothing() {
    let (world, mut h) = upright_drill();
    let clip = copied(&world, &SrcRef::Stock);
    h.execute(&world, ImportModel::from_mesh("other", other_shape()));
    assert!(paste(&world, &mut h, clip, Vec::new()).is_empty());
}

#[test]
fn a_copy_that_has_the_note_gets_it_one_time() {
    let (world, mut h) = upright_drill();
    let clip = copied(&world, &SrcRef::Entity("part".into()));
    h.execute(&world, UpdateModel::new(&world, "part", other_shape()).expect("update"));
    assert_eq!(paste(&world, &mut h, clip, vec![SHAPE.to_owned()]), [SHAPE]);
}

/// The part that the stock copies has gone, and the stock copies another.
#[test]
fn a_stock_from_another_model_holds_the_post() {
    let (world, mut h) = upright_drill();
    let from = |source: &str| StockShape::FromModel { source: source.into() };
    h.execute(&world, SetStock::new(&world, from("part"), Location::default()).expect("stock"));
    let clip = copied(&world, &SrcRef::Stock);
    h.execute(&world, ImportModel::from_mesh("other", other_shape()));
    assert!(paste(&world, &mut h, clip.clone(), Vec::new()).is_empty(), "the stock is as it was");
    h.execute(&world, camcraft_app::commands::DeleteOperation::new(&world, "Pasted").expect("delete"));
    h.execute(&world, SetStock::new(&world, from("other"), Location::default()).expect("stock"));
    assert_eq!(paste(&world, &mut h, clip, Vec::new()), [SHAPE]);
}

/// A change of the setup in one document changes no part.
#[test]
fn a_change_of_the_setup_asks_nothing() {
    let (world, mut h) = upright_drill();
    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup2"));
    h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("move"));
    assert!(review_notes(&world, &model::find_by_name(&world, "Cut").unwrap()).is_empty());
}
