//! A tap drill paired with its thread (#6125, option A of the maintainer's
//! decision): CAD models a tapped hole at the thread's minor diameter, and
//! the tap drill (Ø6.8 for M8 x 1.25, minor Ø6.647) is wider than that
//! wall. When a Tap or Thread operation of the setup threads the same
//! axis, the drill may cut the wall inside the thread's minor-diameter
//! band (ISO 965-1 6H, M8 x 1.25: Ø6.647 to Ø6.912): no gouge and no rapid
//! in the part. Without the pair, with a drill larger than the band
//! (named on its path), or with the drill off the thread's axis, the full
//! verdict stands; the drill's cache stamp follows the pair.
//!
//! Provenance: ISO 724 thread sizes (M8 x 1.25: minor Ø6.647, major Ø8),
//! ISO 965-1 TD1; public handbook tap-drill sizes; our own fixtures.
//!
//! Gate map (M4.4): covers app::operation (tap_pair, tap_core, stamp, job), app::stock_sim (plan_program's paired drill radius).
//! Lane shape (M4.4): all tests here run in seconds.

mod thread_support;

use flecs_ecs::prelude::World;

use camcraft_app::cl::ThreadHand;
use camcraft_app::commands::{AddTool, CreateOperation, DeleteOperation, GenerateOperation, History};
use camcraft_app::drilling::CycleChoice;
use camcraft_app::geo2d::Point2;
use camcraft_app::model;
use camcraft_app::operation::{self, OpParams, OpStatus, SrcRef};
use camcraft_app::tools::{Tool, ToolKind};

use thread_support::*;

/// The blocking warnings of the generated op `name`.
fn blocking_of(world: &World, name: &str) -> Vec<String> {
    let e = model::find_by_name(world, name).expect("op");
    let cache = model::toolpath_of(world, &e).expect("cached path");
    cache.warnings.iter().filter(|w| w.blocks_post()).map(ToString::to_string).collect()
}

fn status(world: &World, name: &str) -> OpStatus {
    operation::status_of(world, &model::find_by_name(world, name).expect("op"))
}

fn regenerate(world: &World, history: &mut History, name: &str) {
    history.execute(world, GenerateOperation::new(world, name).expect("generate"));
}

/// A disc with the M8 hole at its minor wall, the thread mill mounted,
/// and "Drill1": a drill of `diameter` at `xy`, its point to
/// `DRILL_FLOOR`, generated (no thread op yet).
fn drilled(diameter: f64, xy: Point2) -> (World, History) {
    let (world, mut history) = bare_world(R_M8, &[(MULTI, catalog_tool(MULTI))]);
    history.execute(&world, AddTool::new(&world, DRILL, tap_drill(diameter)).expect("drill"));
    let mut params = drill(diameter * 0.5, DRILL_FLOOR);
    if let OpParams::Drill { holes, .. } = &mut params {
        holes[0].xy = xy;
    }
    let op = CreateOperation::new(&world, "Drill1", DRILL, SrcRef::Entity("disc".into()), params).expect("create drill");
    history.execute(&world, op);
    regenerate(&world, &mut history, "Drill1");
    (world, history)
}

fn gouges(warns: &[String]) -> bool {
    warns.iter().any(|w| w.contains("cuts past the finish surface"))
}

/// The M8 x 1.25 thread "Thread1" at the origin, created (not generated).
fn add_thread(world: &World, history: &mut History) {
    let op = CreateOperation::new(world, "Thread1", MULTI, SrcRef::Entity("disc".into()), thread(R_M8, None, ThreadHand::Right, true));
    history.execute(world, op.expect("create thread"));
}

#[test]
fn a_tap_drill_paired_with_its_thread_mill_cuts_no_gouge_and_unpairs_on_delete() {
    // Unpaired: the Ø6.8 drill in the Ø6.647 wall is a gouge and a rapid
    // in the part - the full verdict (the #6125 report: 12 + 12 findings).
    let (world, mut history) = drilled(6.8, Point2::new(0.0, 0.0));
    let before = blocking_of(&world, "Drill1");
    assert!(gouges(&before) && before.iter().any(|w| w.contains("rapid")), "unpaired: {before:?}");
    // The thread op on the same axis pairs the drill: its stamp moves.
    add_thread(&world, &mut history);
    assert_eq!(status(&world, "Drill1"), OpStatus::Stale, "the pair is an input of the drill's stamp");
    regenerate(&world, &mut history, "Drill1");
    assert_eq!(blocking_of(&world, "Drill1"), Vec::<String>::new(), "a paired tap drill in the minor band");
    regenerate(&world, &mut history, "Thread1");
    // The whole program: both verdicts, the post gate and the sim.
    assert_clean(&world);
    // The pair removed: the drill reads Stale, and the gouge is back.
    history.execute(&world, DeleteOperation::new(&world, "Thread1").expect("delete"));
    assert_eq!(status(&world, "Drill1"), OpStatus::Stale, "removing the pair moves the drill's stamp");
    regenerate(&world, &mut history, "Drill1");
    assert!(gouges(&blocking_of(&world, "Drill1")), "unpaired again: the full verdict");
}

#[test]
fn a_tap_drill_paired_with_a_tap_cuts_no_gouge() {
    let (world, mut history) = drilled(6.8, Point2::new(0.0, 0.0));
    let tap = Tool { kind: ToolKind::Tap, diameter: 8.0, shank_d: 6.0, pitch: 1.25, flute_len: 20.0, ..catalog_tool("DR-0600") };
    history.execute(&world, AddTool::new(&world, "TAP-M8", tap).expect("tap"));
    let mut params = drill(R_M8, FLOOR);
    if let OpParams::Drill { cycle, .. } = &mut params {
        *cycle = CycleChoice::Tap;
    }
    let op = CreateOperation::new(&world, "Tap1", "TAP-M8", SrcRef::Entity("disc".into()), params);
    history.execute(&world, op.expect("create tap"));
    regenerate(&world, &mut history, "Drill1");
    assert_eq!(blocking_of(&world, "Drill1"), Vec::<String>::new(), "paired with the M8 tap");
}

/// The sentences on the generated op `name`'s path.
fn notes_of(world: &World, name: &str) -> Vec<String> {
    let e = model::find_by_name(world, name).expect("op");
    model::toolpath_of(world, &e).expect("cached path").path.notes
}

#[test]
fn a_drill_larger_than_the_tap_drill_band_stays_a_gouge_by_name() {
    // Ø6.95 just over the 6H band's Ø6.912, and a major-size Ø8: no thread
    // would be left. The full verdict stands and the path names why.
    for d in [6.95, 8.0] {
        let (world, mut history) = drilled(d, Point2::new(0.0, 0.0));
        add_thread(&world, &mut history);
        regenerate(&world, &mut history, "Drill1");
        assert!(gouges(&blocking_of(&world, "Drill1")), "a Ø{d} drill is a gouge");
        let notes = notes_of(&world, "Drill1");
        let named = format!("the {d:.3} mm drill at (0.000, 0.000) is larger than the tap drill band of M8 x 1.25");
        assert!(notes.iter().any(|n| n.contains(&named) && n.contains("Ø6.647 to Ø6.912, ISO 965-1 6H")), "named: {notes:?}");
    }
}

#[test]
fn a_drill_off_the_threads_axis_stays_a_gouge() {
    // 0.3 mm off the thread's axis: judged at its full Ø6.8 it reaches
    // 3.7 mm from the hole's axis, past the Ø6.647 wall. (Paired by
    // mistake it would read at Ø5.45 and pass - the test tells the two
    // apart.)
    let (world, mut history) = drilled(6.8, Point2::new(0.3, 0.0));
    add_thread(&world, &mut history);
    regenerate(&world, &mut history, "Drill1");
    assert!(gouges(&blocking_of(&world, "Drill1")), "an off-axis drill is a gouge");
}
