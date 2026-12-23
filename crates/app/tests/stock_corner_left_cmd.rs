//! #8438: command pins for a stock corner on carried stock.
//!
//! A 30 degree turn the sim cannot walk is refused by name. A contour
//! to the stock floor moves the corner in by the brim, and a zero stored
//! on the raw corner is off the material.
//!
//! Before, measured on main 8384d13 (still the bug at 535755d4): the
//! contour corner stays at (-30, -30). This file was not executed against
//! that unmodified tree.

use camcraft_app::commands::{
    AddTool, BoxPoint, CreateOperation, CreateSetup, GenerateOperation, History, ImportModel,
    OriginAt, SetSetupRelative, SetSetupStockSource, SetStock, SetWcsOrigin, place_setup_origin,
};
use camcraft_app::geometry::{Point3, cube};
use camcraft_app::machining2d::{Lead, Side};
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::schema::Location;
use camcraft_app::setup_origin;
use camcraft_app::setup_stock::StockSource;
use camcraft_app::stock::StockShape;
use camcraft_app::stock_sim::CARRY_TURN_REFUSAL;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;

/// A turn the stock sim cannot carry is refused by name. The raw block is not used.
#[test]
fn an_unknown_carry_refuses_the_stock_point_by_name() {
    let world = new_world();
    let mut h = History::default();
    h.execute(
        &world,
        ImportModel::from_mesh(
            "part",
            cube(Point3::new(0.0, 0.0, 0.0), Point3::new(20.0, 20.0, 10.0)),
        ),
    );
    h.execute(
        &world,
        SetStock::new(
            &world,
            StockShape::Box {
                dx: 40.0,
                dy: 40.0,
                dz: 20.0,
            },
            Location::default(),
        )
        .expect("stock"),
    );
    h.execute(
        &world,
        CreateSetup::new(&world, Some("Setup1"), None).expect("Setup1"),
    );
    // A generated cut, so the sim walks the program and names the 30 degree
    // turn. With no operation it only says there is nothing to post.
    let tool = catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-0800-4FL")
        .map(|(_, t)| t)
        .expect("tool");
    h.execute(
        &world,
        AddTool::new(&world, "EM-0800-4FL", tool).expect("add"),
    );
    h.execute(
        &world,
        CreateOperation::new(&world, "Face1", "EM-0800-4FL", SrcRef::Stock, face_at(18.0))
            .expect("face"),
    );
    h.execute(
        &world,
        GenerateOperation::new(&world, "Face1").expect("generate"),
    );
    h.execute(
        &world,
        CreateSetup::new(&world, Some("Setup2"), Some("Setup1")).expect("Setup2"),
    );
    h.execute(
        &world,
        SetSetupStockSource::new(&world, "Setup2", StockSource::FromPrevious)
            .expect("from previous"),
    );
    h.execute(
        &world,
        SetSetupRelative::link(&world, "Setup2", "Setup1", [30.0, 0.0, 0.0])
            .expect("30 degree turn"),
    );
    let err = place_setup_origin(&world, "Setup2", &OriginAt::StockBox(BoxPoint::Corner))
        .expect_err("the carry is not known");
    let text = err.to_string();
    assert!(
        text.contains(CARRY_TURN_REFUSAL),
        "named, not the raw block: {text}"
    );
}

fn face_at(z: f64) -> OpParams {
    OpParams::Face {
        floor_stock: 0.0,
        holes: Default::default(),
        tilt: None,
        stepover: 8.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(z),
        top_z: None,
        stepdown: None,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        blend_turns: false,
        blend_radius: None,
        picks: Default::default(),
    }
}

fn contour_to_floor() -> OpParams {
    OpParams::Contour {
        floor_stock: 0.0,
        tilt: None,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(20.0),
        retract_z: Height::fixed(15.0),
        top_z: Height::fixed(10.0),
        bottom_z: Height::fixed(0.0),
        stepdown: 2.0,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        side: Side::Auto,
        lead: Lead::None,
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 0.0,
        tab_height: 0.0,
        entry: camcraft_app::machining3d::Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links: camcraft_app::links::Links::PLANAR,
        chain_overrides: Vec::new(),
        finish: None,
        finish_feed: None,
        picks: Default::default(),
    }
}

/// An 8 mm contour to the stock bottom cuts the 5 mm brim away, including
/// the corner. A skin of no thickness is not that corner.
#[test]
fn a_contour_to_the_floor_moves_the_stock_corner_in_by_the_brim() {
    let world = new_world();
    let mut h = History::default();
    // Part 50 x 50 inside a 60 x 60 block: the brim is 5 mm, and the stock
    // corner is 7.07 mm from the part corner. An 8 mm tool reaches it.
    h.execute(
        &world,
        ImportModel::from_mesh(
            "part",
            cube(
                Point3::new(-25.0, -25.0, 0.0),
                Point3::new(25.0, 25.0, 10.0),
            ),
        ),
    );
    h.execute(
        &world,
        SetStock::new(
            &world,
            StockShape::Box {
                dx: 60.0,
                dy: 60.0,
                dz: 10.0,
            },
            Location::default(),
        )
        .expect("stock"),
    );
    let tool = catalog()
        .into_iter()
        .find(|(n, _)| *n == "EM-0800-4FL")
        .map(|(_, t)| t)
        .expect("tool");
    h.execute(
        &world,
        AddTool::new(&world, "EM-0800-4FL", tool).expect("add tool"),
    );
    h.execute(
        &world,
        CreateSetup::new(&world, Some("Setup1"), None).expect("Setup1"),
    );
    h.execute(
        &world,
        CreateOperation::new(
            &world,
            "Sides",
            "EM-0800-4FL",
            SrcRef::Entity("part".into()),
            contour_to_floor(),
        )
        .expect("create"),
    );
    h.execute(
        &world,
        GenerateOperation::new(&world, "Sides").expect("generate"),
    );
    h.execute(
        &world,
        CreateSetup::new(&world, Some("Setup2"), Some("Setup1")).expect("Setup2"),
    );
    h.execute(
        &world,
        SetSetupStockSource::new(&world, "Setup2", StockSource::FromPrevious)
            .expect("from previous"),
    );
    let at = place_setup_origin(&world, "Setup2", &OriginAt::StockBox(BoxPoint::Corner))
        .expect("corner");
    assert!(
        (at.pos.x + 25.0).abs() < 1.5 && (at.pos.y + 25.0).abs() < 1.5,
        "the corner is the part's, about 5 mm in from the raw stock, not (-30, -30): {at:?}"
    );
    assert!(
        (at.pos.z).abs() < 1e-3,
        "the floor is still the stock bottom: {at:?}"
    );
    // A zero stored on the raw corner, which the contour cut away.
    let raw = Location {
        pos: Point3::new(-30.0, -30.0, 10.0),
        ..Location::default()
    };
    h.execute(
        &world,
        SetWcsOrigin::for_setup(&world, Some("Setup2"), raw).expect("store the raw corner"),
    );
    let words = setup_origin::origin_words(&world, Some("Setup2"), &|v| format!("{v:.2} mm"));
    assert!(
        words.contains("off the stock"),
        "the stored raw corner is off the material: {words}"
    );
    assert!(
        !words.contains("front-left corner"),
        "the raw corner was cut away, so it is not a stock corner: {words}"
    );
}

