//! #10168: an outline that is only a HATCH is no contour, so its hole reads as an outside. A 2D
//! Contour and a 2D Chamfer on side Auto ask, and name the HATCH and its layer. A fill in an outline
//! that is drawn asks nothing. A saved project keeps the answer.
//! Gate map: covers app::operation (dxf_hatch, dxf_outline, contour_sketch_pick, chamfer_sketch),
//! app::project (sketch_dto, skipped_hatch_version).
//! Provenance: our own tests over our own made-up drawings.

use super::broken_outline::{chamfer, cut, layer, refuses};
use super::broken_outline_far::cuts_right;
use super::open_contours::{circle, drawing, hatch, hatch_only, sides};
use super::*;
use serde_json::{json, Value};

const ASKS: [&str; 5] = [
    "cannot determine inside vs outside automatically", "a HATCH on layer 'fill' from X0.000 Y0.000 to X100.000 Y60.000",
    "no contour is drawn on that boundary", "Draw each outline of the part as lines and delete the HATCH, or", "Outside",
];

fn whole() -> SrcRef {
    SrcRef::Entity("plate".into())
}

fn both() -> [(&'static str, OpParams); 2] {
    [("contour", stock_contour_params()), ("chamfer", chamfer())]
}

#[test]
fn a_hole_in_an_outline_that_is_only_a_hatch_asks_for_its_side() {
    for (kind, params) in both() {
        for (how, src) in [("layer", layer("ring")), ("whole", whole())] {
            let tag = format!("hatch-{kind}-{how}");
            refuses(&tag, cut(&tag, &hatch_only().open, |_| (src, params.clone())), &ASKS);
        }
    }
}

/// The text of a chamfer must not offer one Side for a hole and its outline.
#[test]
fn the_way_out_of_a_chamfer_has_no_side_for_one_chain() {
    let why = cut("hatch-words", &hatch_only().open, |_| (layer("ring"), chamfer())).expect_err("asks");
    assert!(why.contains("Outside for the outlines and the islands that stay, Inside for the holes") && !why.contains("per-chain"), "{why}");
}

/// The control: a plate in lines with a section fill. The stated side in the drawing with the
/// HATCH only is the way out.
#[test]
fn a_fill_in_a_drawn_plate_and_a_stated_side_are_cut_as_before() {
    cuts_right(&hatch_only());
}

/// A boundary that is not understood does not stop the import, and it is not silent.
#[test]
fn a_hatch_without_a_boundary_that_can_be_read_asks() {
    let dxf = drawing(&("0\nHATCH\n8\nfill\n".to_owned() + &circle("ring", [50.0, 30.0, 8.0])));
    for (kind, params) in both() {
        let tag = format!("unread-{kind}");
        refuses(&tag, cut(&tag, &dxf, |_| (layer("ring"), params)), &["a HATCH on layer 'fill' whose boundary cannot be read"]);
    }
}

/// A HATCH beside the part, or in it, changes no side.
#[test]
fn a_hatch_that_is_not_round_the_contour_asks_nothing() {
    for (tag, at) in [("beside", [150.0, 0.0, 180.0, 60.0]), ("in-it", [48.0, 28.0, 52.0, 32.0])] {
        let dxf = drawing(&(hatch("fill", at) + &circle("ring", [50.0, 30.0, 8.0])));
        for (kind, params) in both() {
            let made = cut(&format!("{tag}-{kind}"), &dxf, |_| (layer("ring"), params));
            assert!(made.is_ok(), "{tag} {kind}: {made:?}");
        }
    }
}

/// A document with the 2D Contour `Cut` on the layer `ring` of `dxf`.
fn job(tag: &str, dxf: &str) -> (World, History) {
    let dir = tmp_dir(&format!("hatch-{tag}"));
    let world = new_world();
    let mut h = History::default();
    run(&world, &mut h, SetStock::new(&world, StockShape::Box { dx: 300.0, dy: 240.0, dz: 10.0 }, Location::default()), "stock");
    let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).expect("catalog tool").1;
    run(&world, &mut h, AddTool::new(&world, TOOL, tool), "tool");
    let path = write_dxf(&dir, "plate.dxf", dxf);
    run(&world, &mut h, ImportDxf::new(&world, None, &path, &DxfOptions::default()), "dxf");
    run(&world, &mut h, CreateOperation::new(&world, "Cut", TOOL, layer("ring"), stock_contour_params()), "operation");
    let _ = std::fs::remove_dir_all(&dir);
    (world, h)
}

fn opened(file: &Value) -> World {
    let world = new_world();
    project::open(&world, &file.to_string()).unwrap_or_else(|e| panic!("opens: {e}"));
    world
}

fn saved(world: &World) -> Value {
    serde_json::from_str(&project::save_text(world).expect("saves")).expect("json")
}

fn profile(file: &mut Value) -> &mut Value {
    let rows = file["entities"].as_array_mut().expect("entities");
    &mut rows.iter_mut().find(|e| e["kind"] == json!("sketch")).expect("the profile")["sketch"]
}

#[test]
fn a_saved_project_keeps_the_answer_and_an_older_reader_refuses_the_file() {
    let step = json!(project::SKIPPED_HATCH_PROJECT_VERSION);
    for (tag, more) in [("hatch", hatch("fill", [0.0, 0.0, 100.0, 60.0])), ("unread", "0\nHATCH\n8\nfill\n".to_owned())] {
        let (world, _) = job(tag, &drawing(&(more + &circle("ring", [50.0, 30.0, 8.0]))));
        let asks = |world: &World| GenerateOperation::new(world, "Cut").err().unwrap_or_else(|| panic!("{tag}: asks")).to_string();
        let before = asks(&world);
        assert!(before.contains("a HATCH on layer 'fill'"), "{before}");
        let file = saved(&world);
        assert_eq!(file["version"], step, "{tag}: a build that does not know the key must refuse the file");
        let again = opened(&file);
        assert_eq!(asks(&again), before, "{tag}");
        assert_eq!(saved(&again), file, "{tag}");
        assert_eq!(sketch::find(&again, "plate").expect("plate").1, sketch::find(&world, "plate").expect("plate").1);
    }
    let (plain, _) = job("plain", &drawing(&circle("ring", [50.0, 30.0, 8.0])));
    let mut file = saved(&plain);
    assert_eq!(file["version"], json!(project::PROJECT_VERSION), "no hatch, no step");
    assert!(profile(&mut file).get("hatches").is_none());
}

#[test]
fn a_damaged_boundary_in_a_file_refuses_the_file() {
    let (world, _) = job("damaged", &hatch_only().open);
    let file = saved(&world);
    for path in [json!([]), json!([[0.0, 0.0, 0.0]]), json!([[0.0, 0.0, 0.0], [1e300, 0.0, 0.0]]), json!([[1.0, 1.0, 0.0], [1.0, 1.0, 0.0]])] {
        let mut bad = file.clone();
        profile(&mut bad)["hatches"][0]["paths"][0] = path.clone();
        let world = new_world();
        let why = project::open(&world, &bad.to_string()).expect_err("a damaged boundary").to_string();
        assert!(why.contains("DXF profile 'plate'") && why.contains("invalid DXF import summary"), "{path}: {why}");
        assert!(model::named_entities(&world).is_empty(), "no half-loaded document");
    }
}

/// The cut from before knew no HATCH. With the boundary in the drawing it reads Stale and does
/// not post. The other drawing has the fill in a drawn plate, and its good cut stays.
#[test]
fn a_cut_from_before_reads_stale_and_a_good_one_does_not() {
    let ring = circle("ring", [50.0, 30.0, 8.0]);
    let outline = sides("outer", [0.0, 0.0, 100.0, 60.0], 0.0);
    let mut with = saved(&job("with", &hatch_only().open).0);
    let hatches = profile(&mut with)["hatches"].clone();
    for (tag, dxf, status) in [("old", drawing(&ring), OpStatus::Stale), ("good", drawing(&(outline + &ring)), OpStatus::Ok)] {
        let (world, mut h) = job(tag, &dxf);
        run(&world, &mut h, GenerateOperation::new(&world, "Cut"), "generate");
        let mut file = saved(&world);
        profile(&mut file)["hatches"] = hatches.clone();
        file["version"] = json!(project::SKIPPED_HATCH_PROJECT_VERSION);
        let world = opened(&file);
        assert_eq!(operation::status_of(&world, &model::find_by_name(&world, "Cut").expect("op")), status, "{tag}");
        posting::post_set(&world, &camcraft_app::schema::PostRef::Named("Haas".into()));
        assert_eq!(posting::post_setup_unwritten(&world).is_ok(), status == OpStatus::Ok, "{tag}");
    }
}

/// The page shows no Auto side where the operation has none.
#[test]
fn the_chain_rows_show_no_auto_side_in_a_hatch() {
    let job_of = hatch_only();
    for (dxf, side) in [(&job_of.open, None), (&job_of.closed, Some(Side::Inside))] {
        let (world, _) = job("rows", dxf);
        let infos = operation::sketch_chain_infos(&world, &layer("ring"));
        assert_eq!(infos.iter().map(|i| i.auto_side).collect::<Vec<_>>(), [side]);
    }
}
