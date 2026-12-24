//! #8329: a fixture that stands over another fixture with a gap stands on it
//! on the machine, so the lower one is higher than the model shows. A cut
//! past the part towards it must not pass the gate on the modelled height.
//! Provenance: the job of the issue (60 x 48 x 12 part on a 30 x 30 x 3
//! block on a 12 x 12 in plate); no vendor material consulted.
//!
//! Gate map (#8329): covers app::fixture_stack, app::posting
//! (verification), app::commands (ConfirmFixtureGap), app::project (fixture).

use flecs_ecs::prelude::World;

use camcraft_app::accessory::Accessory;
use camcraft_app::commands::{
    AccessoryPlacement, AddTool, ConfirmFixtureGap, CreateOperation, GenerateOperation, History, ImportModel, InsertAccessory,
    InsertPlate, InsertVise, MoveFixture, PlatePlacement, SetStock, TagFixture, VisePlacement,
};
use camcraft_app::fixture_stack::gaps;
use camcraft_app::geometry::{IDENTITY_Q, Mesh, Point3, Triangle, cube};
use camcraft_app::machining2d::{Lead, Side};
use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::plate;
use camcraft_app::posting;
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::vise;
use camcraft_app::world::new_world;

const TOOL: &str = "EM-1000-4FL";

fn at(x: f64, y: f64, z: f64) -> Location {
    Location { pos: Point3::new(x, y, z), rot: IDENTITY_Q }
}

fn contour(bottom: f64) -> OpParams {
    OpParams::Contour {
        floor_stock: 0.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(30.0),
        retract_z: Height::fixed(20.0),
        top_z: Height::fixed(12.0),
        bottom_z: Height::fixed(bottom),
        stepdown: 4.0,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: true,
        side: Side::Auto,
        lead: Lead::None,
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 5.0,
        tab_height: 1.0,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        links: camcraft_app::links::Links::PLANAR,
        chain_overrides: Vec::new(),
        finish: None,
        finish_feed: None,
        picks: Default::default(),
    }
}

/// The part in its own stock (Z 0..12) and a contour round it to `bottom`.
fn part(bottom: f64) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(0.0, 0.0, 0.0), Point3::new(60.0, 48.0, 12.0))));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 48.0, dz: 12.0 }, Location::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("tool");
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
    h.execute(&world, CreateOperation::new(&world, "Op", TOOL, SrcRef::Entity("part".into()), contour(bottom)).expect("op"));
    h.execute(&world, GenerateOperation::new(&world, "Op").expect("generates"));
    (world, h)
}

/// The block under the part (Z -3..0).
fn block(world: &World, h: &mut History) {
    let b = Accessory::Block { length: 30.0, width: 30.0, height: 3.0 };
    h.execute(world, InsertAccessory::new(world, &b, None, AccessoryPlacement::At(at(30.0, 24.0, -3.0))).expect("block"));
}

/// The plate under the block, its top at `top`.
fn plate_at(world: &World, h: &mut History, top: f64) {
    let p = plate::preset("12 x 12 in").expect("preset").params();
    h.execute(world, InsertPlate::new(world, &p, None, PlatePlacement::At(at(-122.4, -128.4, top))).expect("plate"));
}

#[test]
fn a_cut_into_the_plate_that_the_block_stands_on_is_struck() {
    let (world, mut h) = part(-4.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -3.0);
    let problems = posting::verification_gate(&world);
    assert!(problems.iter().any(|p| p.contains("strikes a fixture")), "{problems:?}");
}

#[test]
fn a_plate_modelled_under_a_gap_holds_the_post_by_name_with_the_distance() {
    let (world, mut h) = part(-4.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -5.0);
    let problems = posting::verification_gate(&world);
    assert!(
        problems.iter().any(|p| p.starts_with("fixture '1-2-3 block'") && p.contains(PLATE) && p.contains("2.000 mm")),
        "the block hangs 2 mm over the plate and nothing holds the post: {problems:?}"
    );
}

const PLATE: &str = "Plate 12 x 12 in";

/// The problems about a gap between two fixtures.
fn held(world: &World) -> Vec<String> {
    posting::verification_gate(world).into_iter().filter(|p| p.contains("is modelled") && p.contains("over fixture")).collect()
}

fn mesh(world: &World, h: &mut History, name: &str, tris: Vec<Triangle>) {
    h.execute(world, ImportModel::from_mesh(name, Mesh::from_facets(tris)));
    h.execute(world, TagFixture::new(world, name, None).expect("tag"));
}

fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Vec<Triangle> {
    cube(Point3::new(x.0, y.0, z.0), Point3::new(x.1, y.1, z.1)).facets.to_vec()
}

/// The job of the issue with the plate 2 mm low; the name of the block.
fn low_plate() -> (World, History, String) {
    let (world, mut h) = part(0.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -5.0);
    let found = gaps(&world);
    assert_eq!(found.len(), 1, "{found:?}");
    let name = found[0].fixture.clone();
    (world, h, name)
}

/// Normal jobs still post: nothing under the lowest fixture is no gap.
#[test]
fn the_lowest_fixture_stands_on_the_table() {
    let (world, mut h) = part(0.0);
    block(&world, &mut h);
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new(), "a block alone");
    plate_at(&world, &mut h, -3.0);
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new(), "the block on its plate");
}

#[test]
fn the_gap_is_held_at_each_step_of_the_stack() {
    let (world, mut h) = part(0.0);
    block(&world, &mut h);
    mesh(&world, &mut h, "Riser", slab((0.0, 60.0), (0.0, 48.0), (-20.0, -3.0)));
    plate_at(&world, &mut h, -21.5);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains("'Riser' is modelled 1.500 mm over"), "{problems:?}");
}

#[test]
fn a_fixture_beside_the_part_that_carries_nothing_is_not_judged() {
    let (world, mut h) = part(0.0);
    plate_at(&world, &mut h, 0.0);
    mesh(&world, &mut h, "Stop", slab((62.0, 70.0), (0.0, 10.0), (3.0, 8.0)));
    assert_eq!(held(&world), Vec::<String>::new());
}

#[test]
fn a_vise_over_its_plate_is_held_and_parallels_on_its_floor_are_not() {
    let (world, mut h) = part(0.0);
    let size = vise::size("5 in").expect("5 in").half_open();
    let cmd = InsertVise::new(&world, &size, None, VisePlacement::FitStock).expect("vise");
    let name = cmd.name().to_owned();
    h.execute(&world, cmd);
    assert_eq!(held(&world), Vec::<String>::new(), "a vise alone");
    let parallels = Accessory::Parallels { height: 10.0, thickness: 5.0, length: 60.0, spacing: 20.0 };
    let under = AccessoryPlacement::UnderStockInVise { vise: name.clone(), above: 5.0 };
    h.execute(&world, InsertAccessory::new(&world, &parallels, None, under).expect("parallels"));
    assert_eq!(held(&world), Vec::<String>::new(), "parallels on the vise floor");
    let e = camcraft_app::model::find_by_name(&world, &name).expect("vise");
    let base = camcraft_app::model::entity_world_aabb(&world, &e).expect("box").min.z;
    plate_at(&world, &mut h, base - 0.5);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains(&name) && problems[0].contains("0.500 mm"), "{problems:?}");
}

/// A stud that points up out of an imported base: no gap where the base
/// touches, and it hides none where the base is low.
#[test]
fn a_narrow_stud_on_an_imported_base_makes_no_gap_and_hides_none() {
    for (base_top, want) in [(-3.0, 0), (-5.0, 1)] {
        for (x, y) in [(20.0, 24.0), (50.0, 24.0)] {
            let (world, mut h) = part(0.0);
            block(&world, &mut h);
            // One solid: the stud goes down into the base.
            let mut base = slab((-20.0, 80.0), (-20.0, 70.0), (-30.0, base_top));
            base.extend(slab((x, x + 3.0), (y, y + 3.0), (-10.0, -0.5)));
            mesh(&world, &mut h, "Base", base);
            let problems = held(&world);
            assert_eq!(problems.len(), want, "base at {base_top}, stud at {x}: {problems:?}");
        }
    }
}

/// #8329 pre-check A: a base with a recessed underside. Its 10 mm rim lies
/// beside the stock box, so the faces at its lowest Z never touch the
/// stock's plan; the whole fixture stands over the stock and its 2 mm gap
/// over the plate must be held, not passed silently.
#[test]
fn a_recessed_underside_is_judged_by_the_whole_fixture_and_holds_its_gap() {
    let (world, mut h) = part(0.0);
    plate_at(&world, &mut h, -5.0);
    // The rim: four 10 mm bands, Z -3..0, around the recess. The recessed
    // region (x -20..80, y -20..70) covers the stock's plan; its ceiling is
    // the body's bottom at Z -1.5.
    let mut base = slab((-30.0, -20.0), (-30.0, 80.0), (-3.0, 0.0));
    base.extend(slab((80.0, 90.0), (-30.0, 80.0), (-3.0, 0.0)));
    base.extend(slab((-20.0, 80.0), (-30.0, -20.0), (-3.0, 0.0)));
    base.extend(slab((-20.0, 80.0), (70.0, 80.0), (-3.0, 0.0)));
    base.extend(slab((-20.0, 80.0), (-20.0, 70.0), (-1.5, 0.0)));
    mesh(&world, &mut h, "Base", base);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains("'Base' is modelled 2.000 mm over"), "{problems:?}");
}

/// #8329 pre-check B1: a dowel 5 mm under the base's seat, and a plate
/// without a bore. The tip is the lowest face and reaches into the plate;
/// reading it alone answers Carried and hides the seat's 2 mm gap.
#[test]
fn a_dowel_under_the_seat_holds_the_seat_gap_over_a_plate_without_a_bore() {
    let (world, mut h) = part(0.0);
    plate_at(&world, &mut h, -5.0);
    // One solid: the seat (Z -3..0, its bottom 2 mm over the plate) and the
    // dowel (4 x 4, 5 mm under the seat, into it by 2).
    let mut base = slab((-10.0, 70.0), (-5.0, 55.0), (-3.0, 0.0));
    base.extend(slab((28.0, 32.0), (22.0, 26.0), (-8.0, -2.0)));
    mesh(&world, &mut h, "Base", base);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains("'Base' is modelled 2.000 mm over"), "{problems:?}");
}

/// #8329 pre-check B2: the same dowel, and the plate has a through bore for
/// it. The tip passes the bore and no face is under it; reading the tip
/// alone answers Nothing and hides the seat's 2 mm gap.
#[test]
fn a_dowel_in_a_through_bore_holds_the_seat_gap() {
    let (world, mut h) = part(0.0);
    // The plate with a through bore: four slabs around a 6 x 6 bore at the
    // dowel, its top at Z -5.
    let mut plate = slab((-40.0, 27.0), (-40.0, 90.0), (-35.0, -5.0));
    plate.extend(slab((33.0, 100.0), (-40.0, 90.0), (-35.0, -5.0)));
    plate.extend(slab((27.0, 33.0), (-40.0, 21.0), (-35.0, -5.0)));
    plate.extend(slab((27.0, 33.0), (27.0, 90.0), (-35.0, -5.0)));
    mesh(&world, &mut h, "Bored plate", plate);
    let mut base = slab((-10.0, 70.0), (-5.0, 55.0), (-3.0, 0.0));
    base.extend(slab((28.0, 32.0), (22.0, 26.0), (-8.0, -2.0)));
    mesh(&world, &mut h, "Base", base);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains("'Base' is modelled 2.000 mm over"), "{problems:?}");
}

/// #8329 pre-check C: a stop that reaches 0.00001 mm into the side of the
/// block, spanning the block's bottom in Z. The sliver of overlap is over
/// `MIN_AREA` but no machine sees it; it must not count as a carrier and
/// hide the block's 2 mm gap over the plate.
#[test]
fn a_stop_a_hair_into_the_block_side_does_not_carry_it() {
    let (world, mut h) = part(0.0);
    block(&world, &mut h);
    plate_at(&world, &mut h, -5.0);
    // The stop stands on the plate, its side 0.00001 mm inside the block's
    // side (x 45), and it spans the block's bottom (Z -3) in Z.
    mesh(&world, &mut h, "Stop", slab((44.99999, 53.0), (0.0, 10.0), (-5.0, -2.5)));
    let problems = held(&world);
    assert!(
        problems.len() == 1 && problems[0].contains("'1-2-3 block'") && problems[0].contains("2.000 mm"),
        "{problems:?}"
    );
}

/// #8329 pre-check B3: a dowel in a blind bore. The bore floor lies 4 mm
/// under the tip and the seat 2 mm over the plate; the gap the post holds is
/// the seat's 2.000 mm, not the dowel's 4.000 mm to the bore floor.
#[test]
fn a_dowel_in_a_blind_bore_holds_the_seat_gap_not_the_bore_floor() {
    let (world, mut h) = part(0.0);
    // The plate with a blind bore: four slabs around a 6 x 6 bore at the
    // dowel, its top at Z -5, and the bore floor at Z -12.
    let mut plate = slab((-40.0, 27.0), (-40.0, 90.0), (-40.0, -5.0));
    plate.extend(slab((33.0, 100.0), (-40.0, 90.0), (-40.0, -5.0)));
    plate.extend(slab((27.0, 33.0), (-40.0, 21.0), (-40.0, -5.0)));
    plate.extend(slab((27.0, 33.0), (27.0, 90.0), (-40.0, -5.0)));
    plate.extend(slab((27.0, 33.0), (21.0, 27.0), (-40.0, -12.0)));
    mesh(&world, &mut h, "Bored plate", plate);
    // One solid: the seat (Z -3..0, its bottom 2 mm over the plate) and the
    // dowel (4 x 4, its tip 4 mm over the bore floor, into the bore by 3).
    let mut base = slab((-10.0, 70.0), (-5.0, 55.0), (-3.0, 0.0));
    base.extend(slab((28.0, 32.0), (22.0, 26.0), (-8.0, -2.0)));
    mesh(&world, &mut h, "Base", base);
    let problems = held(&world);
    assert!(problems.len() == 1 && problems[0].contains("'Base' is modelled 2.000 mm over"), "{problems:?}");
}

/// #8329 pre-check B3 at the right height: the seat touches the plate and
/// the dowel tip floats 2 mm over the bore floor. The contact carries; the
/// floating tip makes no gap of its own and hides none.
#[test]
fn a_dowel_in_a_blind_bore_at_the_right_height_is_free() {
    let (world, mut h) = part(0.0);
    // The plate with a blind bore: its top at Z -3, the bore floor at Z -10.
    let mut plate = slab((-40.0, 27.0), (-40.0, 90.0), (-40.0, -3.0));
    plate.extend(slab((33.0, 100.0), (-40.0, 90.0), (-40.0, -3.0)));
    plate.extend(slab((27.0, 33.0), (-40.0, 21.0), (-40.0, -3.0)));
    plate.extend(slab((27.0, 33.0), (27.0, 90.0), (-40.0, -3.0)));
    plate.extend(slab((27.0, 33.0), (21.0, 27.0), (-40.0, -10.0)));
    mesh(&world, &mut h, "Bored plate", plate);
    let mut base = slab((-10.0, 70.0), (-5.0, 55.0), (-3.0, 0.0));
    base.extend(slab((28.0, 32.0), (22.0, 26.0), (-8.0, -2.0)));
    mesh(&world, &mut h, "Base", base);
    assert_eq!(held(&world), Vec::<String>::new(), "the seat touches the plate: no gap");
}

#[test]
fn the_word_covers_the_gap_that_was_shown_and_ends_with_it() {
    let (world, mut h, name) = low_plate();
    assert_eq!(held(&world).len(), 1);
    h.execute(&world, ConfirmFixtureGap::new(&world, &name).expect("confirm"));
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new());
    assert!(ConfirmFixtureGap::new(&world, &name).is_err(), "nothing waits any more");
    h.undo(&world);
    assert_eq!(held(&world).len(), 1, "one undo step");
    h.redo(&world);
    assert_eq!(held(&world), Vec::<String>::new());

    // The plate moves aside: the same gap. It moves down: another one.
    h.execute(&world, MoveFixture::locating(&world, PLATE, at(-120.0, -120.0, -5.0)).expect("move"));
    assert_eq!(held(&world), Vec::<String>::new(), "the gap did not change");
    h.execute(&world, MoveFixture::locating(&world, PLATE, at(-120.0, -120.0, -5.1)).expect("move"));
    assert!(held(&world).first().is_some_and(|p| p.contains("2.100 mm")), "{:?}", held(&world));
}

#[test]
fn the_word_is_kept_in_the_project_file() {
    let (world, mut h, name) = low_plate();
    h.execute(&world, ConfirmFixtureGap::new(&world, &name).expect("confirm"));
    let text = camcraft_app::project::save_text(&world).expect("saves");
    let back = new_world();
    camcraft_app::project::open(&back, &text).expect("loads");
    assert_eq!(gaps(&back), gaps(&world));
    assert!(gaps(&back)[0].confirmed);
}

#[test]
fn a_word_is_refused_by_name_where_there_is_no_gap() {
    let (world, _, _) = low_plate();
    for (name, why) in [(PLATE, "has no gap"), ("part", "not a fixture"), ("nobody", "nobody")] {
        let said = ConfirmFixtureGap::new(&world, name).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(said.contains(why), "{name}: {said}");
    }
}

#[test]
fn the_gap_is_confirmed_over_mcp() {
    use serde_json::{Value, json};
    let (world, _, name) = low_plate();
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("gap.camproj");
    camcraft_app::project::save(&world, &path).expect("saves");
    let mut server = camcraft_app::mcp::Server::new();
    let mut ask = |method: &str, params: Value| {
        server.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).expect("a reply")
    };
    ask("initialize", json!({ "protocolVersion": "2025-06-18" }));
    let opened = ask("tools/call", json!({ "name": "open_project", "arguments": { "path": path } }));
    assert_ne!(opened["result"]["isError"], json!(true), "{opened}");
    let mut confirm = |name: &str| ask("tools/call", json!({ "name": "confirm_fixture_gap", "arguments": { "name": name } }));
    let said = confirm(&name);
    let body = &said["result"]["structuredContent"];
    assert_eq!((&body["over"], &body["gap"]), (&json!(PLATE), &json!(2.0)), "{said}");
    let again = confirm(&name);
    assert_eq!(again["result"]["isError"], json!(true), "{again}");
}
