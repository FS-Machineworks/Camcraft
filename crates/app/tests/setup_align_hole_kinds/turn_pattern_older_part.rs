//! #8879: an older file whose part was turned by its own transform (the
//! setup stays unaligned) lost the direction statement of #8412, so the
//! folder of a non-hole operation never asked and copy 2 posted outside
//! the turned part with no note. The rows pin the load-time question for
//! `SrcRef::Entity`, `SrcRef::Stock` and `SrcRef::Selection`, the folder
//! that was empty at the load, the review that survives the next save,
//! and the two states that ask nothing.
//! Provenance: the probe of the #8412 review, over the plate of the parent suite.
use super::turn_pattern::{notes, regroup, row};
use super::*;
use camcraft_app::commands::turn_places::DIRECTION;
use camcraft_app::commands::{CreatePatternFolder, MarkOperationReviewed, MoveModel, TagFixture, TurnFixture};
use camcraft_app::operation::{FeatureSel, GeoSel};
use camcraft_app::project::{open, save_text};
use camcraft_app::schema::PatternOrder;

const MILL: &str = "EM-0600-4FL";

/// The Contour on `src` in a folder of two, then the turn of the part by
/// its own transform: the setup stays unaligned and only the model's
/// transform holds the turn.
fn turned_part(src: SrcRef) -> (World, History, String) {
    let (world, mut h) = document(Case::Baked, MILL);
    h.execute(&world, CreateOperation::new(&world, "Cut", MILL, src, contour_params()).expect("a contour"));
    let folder = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], 2), PatternOrder::ByTool, &["Cut".into()]).expect("folder");
    let key = folder.name().to_owned();
    h.execute(&world, folder);
    let rot = setup_align::rotation_from_angles([0.0, 0.0, 90.0]).expect("turn");
    h.execute(&world, MoveModel::new(&world, "part", Location { rot, ..Default::default() }).expect("turn of the part"));
    assert_eq!(notes(&world, "Cut"), [DIRECTION], "the live turn holds");
    (world, h, key)
}

/// The file of a version before #8412: the direction statement is out, the
/// turned transform of the part stays.
fn older(text: &str) -> String {
    let mut file: serde_json::Value = serde_json::from_str(text).unwrap();
    let mut rows = file["entities"].as_array_mut().unwrap().iter_mut().filter_map(|e| e.get_mut("pattern")?.as_object_mut());
    assert!(rows.any(|p| p.remove("direction").is_some()), "the current save states the turn");
    file.to_string()
}

fn opened(text: &str) -> World {
    let world = new_world();
    open(&world, text).unwrap();
    world
}

/// The post of a loaded world: copy 1 generates, and the post refuses while
/// the copies wait for the direction.
fn held_post(world: &World) -> String {
    let mut h = History::default();
    h.execute(world, GenerateOperation::new(world, "Cut").expect("copy 1 generates"));
    posting::post_setup_unwritten(world).expect_err("the copies are not on the part").to_string()
}

/// #8879 row 1: the older file with the turned part and the Contour on the
/// part entity. Copy 2 posted outside the turned part with no note.
#[test]
fn an_older_file_with_a_turned_part_holds_the_contour_on_the_part() {
    let (world, _h, _folder) = turned_part(SrcRef::Entity("part".into()));
    let old = opened(&older(&save_text(&world).unwrap()));
    assert_eq!(notes(&old, "Cut"), [DIRECTION], "the copies are not on the turned part");
    let why = held_post(&old);
    assert!(why.contains("direction of the copies"), "{why}");
}

/// #8879 row 2: the same older file with the Contour on the stock. The
/// stock names no model, so only the document's turned part speaks.
#[test]
fn an_older_file_with_a_turned_part_holds_the_contour_on_the_stock() {
    let (world, _h, _folder) = turned_part(SrcRef::Stock);
    let old = opened(&older(&save_text(&world).unwrap()));
    assert_eq!(notes(&old, "Cut"), [DIRECTION], "the copies are not on the turned part");
    let why = held_post(&old);
    assert!(why.contains("direction of the copies"), "{why}");
}

/// #8879 row 3: the same older file with the Contour on a selected face of
/// the part. The selection names the turned model too.
#[test]
fn an_older_file_with_a_turned_part_holds_the_contour_on_a_selection() {
    let face = GeoSel { entity: "part".into(), feature: FeatureSel::Face(0) };
    let (world, _h, _folder) = turned_part(SrcRef::Selection(vec![face]));
    let old = opened(&older(&save_text(&world).unwrap()));
    assert_eq!(notes(&old, "Cut"), [DIRECTION], "the copies are not on the turned part");
}

/// #8879 row 4: the folder was empty when the older file loaded, and the
/// member joins after it. The question is the folder's, not the member's.
#[test]
fn an_older_file_asks_the_folder_that_was_empty_at_the_load() {
    let (world, mut h, folder) = turned_part(SrcRef::Entity("part".into()));
    regroup(&world, &mut h, &folder, &[]);
    let old = opened(&older(&save_text(&world).unwrap()));
    regroup(&old, &mut History::default(), &folder, &["Cut"]);
    assert_eq!(notes(&old, "Cut"), [DIRECTION], "the folder turned while it was empty");
}

/// #8879 row 5: a part that only moved and a fixture that turned are not
/// the turn of a part. The live turn marks the folder and the file keeps
/// it; the older file (the statement out) asks nothing, because the scan
/// reads the models and a fixture is not the part.
#[test]
fn a_moved_part_and_a_turned_fixture_ask_nothing() {
    let (world, mut h) = document(Case::Baked, MILL);
    h.execute(&world, CreateOperation::new(&world, "Cut", MILL, SrcRef::Entity("part".into()), contour_params()).expect("a contour"));
    let folder = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], 2), PatternOrder::ByTool, &["Cut".into()]).expect("folder");
    h.execute(&world, folder);
    let plug = moved(target(), Point3::new(200.0, 0.0, 0.0), [0.0, 0.0, 0.0, 1.0]);
    h.execute(&world, ImportModel::from_mesh("other", Mesh::from_facets(plug)));
    let shift = Location { pos: Point3::new(4.0, 1.0, 0.0), ..Default::default() };
    h.execute(&world, MoveModel::new(&world, "part", shift).expect("move"));
    h.execute(&world, TagFixture::new(&world, "other", Some("Setup1")).expect("tag"));
    h.execute(&world, TurnFixture::new(&world, "other", 2, -90.0).expect("turn of the fixture"));
    let old = opened(&older(&save_text(&world).unwrap()));
    assert!(!notes(&old, "Cut").iter().any(|n| n == DIRECTION), "a moved part and a turned fixture are not a turned part");
}

/// #8879 row 6: one review of the held older file is enough, also after the
/// next save and load.
#[test]
fn one_review_of_the_older_file_survives_the_next_save() {
    let (world, _h, _folder) = turned_part(SrcRef::Entity("part".into()));
    let old = opened(&older(&save_text(&world).unwrap()));
    assert_eq!(notes(&old, "Cut"), [DIRECTION], "the older file holds");
    History::default().execute(&old, MarkOperationReviewed::new(&old, "Cut").expect("one review"));
    let done = new_world();
    open(&done, &save_text(&old).unwrap()).unwrap();
    assert!(notes(&done, "Cut").is_empty(), "one review is enough");
}

/// #8879 row 7: a folder made after the turn states its own direction. The
/// load asks nothing of it.
#[test]
fn a_folder_made_after_the_turn_does_not_ask() {
    let (world, mut h) = document(Case::Baked, MILL);
    h.execute(&world, CreateOperation::new(&world, "Cut", MILL, SrcRef::Entity("part".into()), contour_params()).expect("a contour"));
    let rot = setup_align::rotation_from_angles([0.0, 0.0, 90.0]).expect("turn");
    h.execute(&world, MoveModel::new(&world, "part", Location { rot, ..Default::default() }).expect("turn of the part"));
    let folder = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], 2), PatternOrder::ByTool, &["Cut".into()]).expect("folder");
    h.execute(&world, folder);
    let own = new_world();
    open(&own, &save_text(&world).unwrap()).unwrap();
    assert!(!notes(&own, "Cut").iter().any(|n| n == DIRECTION), "the folder states its own direction");
}