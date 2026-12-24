//! #8605: a part that is a fixture while it turns keeps its holes and asks
//! for the direction of its pattern folder. The post had a hole beside the
//! part, with no message.
//! Provenance: the probe of uma-tmike (#8431), over the parent suite.
use super::turn::{drill_holes, upright_drill};
use super::turn_carried::on_the_part;
use super::turn_pattern::{assert_held, notes, row};
use super::*;
use camcraft_app::commands::turn_places::DIRECTION;
use camcraft_app::commands::{
    CreatePatternFolder, InsertPlate, MarkOperationReviewed, MoveFixture, PlaceOnPlate, PlatePlacement, TagFixture, TurnFixture,
    UntagFixture,
};
use camcraft_app::plate::{self, MountAt};
use camcraft_app::schema::PatternOrder;

/// The two-hole Drill in a folder, on a part that is a fixture now.
fn tagged() -> (World, History) {
    let (world, mut h) = upright_drill();
    let folder = CreatePatternFolder::new(&world, &row([1.0, 0.0, 0.0], 2), PatternOrder::ByTool, &["Cut".into()]);
    h.execute(&world, folder.expect("folder"));
    h.execute(&world, TagFixture::new(&world, "part", Some("Setup1")).expect("tag"));
    (world, h)
}

fn on_plate(world: &World, h: &mut History) -> String {
    let p = plate::preset("300 x 300 mm").expect("preset").params();
    let at = Location { pos: Point3::new(-150.0, -150.0, -50.0), ..Default::default() };
    let cmd = InsertPlate::new(world, &p, None, PlatePlacement::At(at)).expect("plate");
    let name = cmd.name().to_owned();
    h.execute(world, cmd);
    name
}

fn place(world: &World, h: &mut History, plate: &str, yaw: f64) {
    h.execute(world, PlaceOnPlate::new(world, "part", plate, MountAt::Hole("C3".into()), yaw).expect("on the plate"));
}

/// Each fixture command that turns the part, or what it stands on.
#[test]
fn a_part_that_turns_as_a_fixture_keeps_its_holes_and_asks_for_the_direction() {
    for route in ["turn", "place", "plate"] {
        let (world, mut h) = tagged();
        let plate = on_plate(&world, &mut h);
        if route == "plate" {
            place(&world, &mut h, &plate, 0.0);
            assert!(notes(&world, "Cut").is_empty(), "no turn yet");
        }
        let before = drill_holes(&world);
        match route {
            "turn" => h.execute(&world, TurnFixture::new(&world, "part", 2, -90.0).expect("turn")),
            "place" => place(&world, &mut h, &plate, 90.0),
            _ => h.execute(&world, TurnFixture::new(&world, &plate, 2, 90.0).expect("turn of the plate")),
        }
        assert_eq!(notes(&world, "Cut"), [DIRECTION], "{route}: held while it is a fixture");
        let after = drill_holes(&world);
        assert_ne!(after, before, "{route}");
        h.execute(&world, UntagFixture::new(&world, "part").expect("untag"));
        on_the_part(&world);
        assert_held(&world, &mut h, route);
        assert!(h.undo(&world) && h.undo(&world) && h.undo(&world), "the path, the tag and the turn");
        assert_eq!(drill_holes(&world), before, "{route}: undo");
        assert!(notes(&world, "Cut").is_empty(), "{route}: undo");
    }
}

/// A move with no turn takes the holes along and asks nothing. The turn of a
/// fixture that no operation cuts asks nothing.
#[test]
fn a_shift_and_a_different_fixture_ask_nothing() {
    let (world, mut h) = tagged();
    let at = Location { pos: Point3::new(7.0, 3.0, 0.0), ..Default::default() };
    h.execute(&world, MoveFixture::new(&world, "part", at).expect("move"));
    let plate = on_plate(&world, &mut h);
    h.execute(&world, TurnFixture::new(&world, &plate, 2, 90.0).expect("a plate with nothing on it"));
    assert!(notes(&world, "Cut").is_empty());
    assert!(MarkOperationReviewed::new(&world, "Cut").is_err(), "nothing to review");
    h.execute(&world, UntagFixture::new(&world, "part").expect("untag"));
    on_the_part(&world);
}
