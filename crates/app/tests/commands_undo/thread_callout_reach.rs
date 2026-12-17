//! #6374 (S6b): the callout clause reads what the post writes. A copy of a
//! pattern folder, a stated bottom and the floor of a thread mill can each take
//! a tool into another replaced thread than the hole list says.
//! Provenance: our own pins over `testdata/models/plate/thread_plate.step`.

use camcraft_app::operation::OpParams;
use camcraft_app::thread_callouts_cmd::EditThreadCallouts;
use camcraft_app::{model, thread_callout_ops};
use serde_json::json;

use super::thread_callout_ops::{Job, X};

/// The tap is right at its own place. Its copy stands on the M6x1.
#[test]
fn a_pattern_copy_on_another_callout_is_held_by_name() {
    let mut job = Job::new();
    job.replace_all();
    job.op("Drill", "DR-0680", "Open");
    job.op("Drill", "TAP-M8", "Tap");
    assert!(job.held().is_empty(), "{:?}", job.held());
    for order in ["by_tool", "by_part"] {
        let folder = job.ok("create_pattern_folder", json!({ "members": ["Open", "Tap"], "order": order,
            "pattern": { "type": "linear", "dir": [-1.0, 0.0], "count": 2, "spacing": 16.0 } }));
        let why = job.held();
        assert_eq!(why.len(), 1, "{order}: {why:?}");
        assert!(why[0].contains("Tap: cuts a 8.000 x 1.2500 mm") && why[0].contains("(10.000, 12.000") && why[0].contains("is M6x1"), "{order}: {why:?}");
        assert!(job.post("copy").expect_err("held").contains("is M6x1"));
        // A folder without copies posts the members once.
        let key = folder["key"].as_str().expect("a key").to_owned();
        job.ok("edit_pattern_folder", json!({ "name": key, "suppressed": true }));
        assert!(job.held().is_empty(), "{order}: {:?}", job.held());
        job.ok("delete_pattern_folder", json!({ "name": key }));
    }
}

/// The hole list says Z 7 to 6, over the part. The stated bottom takes the tap through.
#[test]
fn a_tap_that_a_stated_bottom_takes_into_the_thread_is_held_by_name() {
    let mut job = Job::new();
    job.replace();
    job.op("Drill", "DR-0680", "Open");
    job.ok("edit_tool", json!({ "name": "TAP-M8", "patch": { "thread_hand": "left" } }));
    job.ok("add_operation", json!({ "kind": "Drill", "tool": "TAP-M8", "source": "part", "name": "Tap", "params": {
        "holes": [{ "xy": [X, 12.0], "radius": 3.4, "entry_z": 7.0, "floor_z": 6.0, "through": false }], "top_z": 8.0, "bottom_z": 0.0 } }));
    let why = job.held().join("\n");
    assert!(why.contains("left-hand thread") && why.contains("is M8x1.25"), "{why}");
    assert!(job.post("deep").is_err());
    job.ok("edit_operation", json!({ "name": "Tap", "params": { "bottom_z": 6.0 } }));
    assert!(job.held().is_empty(), "it stops over the part: {:?}", job.held());
}

/// The floor of a thread mill is the stated bottom too.
#[test]
fn a_thread_mill_that_a_stated_bottom_takes_into_the_thread_is_held_by_name() {
    let mut job = Job::new();
    job.replace();
    job.op("Drill", "DR-0680", "Open");
    job.ok("add_operation", json!({ "kind": "Thread", "tool": "TM-0600-P125", "source": "part", "name": "Mill", "params": { "hand": "left",
        "holes": [{ "xy": [X, 12.0], "radius": 3.3234375, "entry_z": 7.0, "floor_z": 6.0, "through": false }], "top_z": 8.0, "bottom_z": 1.0 } }));
    let why = job.held().join("\n");
    assert!(why.contains("left-hand thread") && why.contains("is M8x1.25"), "{why}");
}

#[test]
fn a_second_pick_on_a_replaced_thread_is_the_same_hole() {
    let mut job = Job::new();
    job.replace();
    job.op("Thread", "TM-0600-P125", "Mill");
    // On the wall that the model shows, but off the nominal radius by more than a pick forgives.
    let (failed, why) = job.call("add_picked_hole", json!({ "name": "Mill", "at": [X + 3.55, 12.0, 2.5] }));
    assert!(failed && why.to_string().contains("already in the list as number 1"), "{why}");
}

/// A model that is the raw stock only says nothing of the finished part.
#[test]
fn a_callout_of_the_raw_stock_is_not_the_callout_of_the_part() {
    let mut job = Job::new();
    job.replace();
    job.ok("duplicate_model", json!({ "name": "part" }));
    let copy = model::named_entities(&job.world).into_iter().find(|(n, e)| n != "part" && model::is_model(&job.world, e)).expect("the copy").0;
    job.ok("set_stock", json!({ "from_model": copy }));
    EditThreadCallouts::restore(&job.world, "part", &[job.m8]).expect("restored").run(&mut job.h, &job.world);
    job.ok("add_operation", json!({ "name": "Mill", "kind": "Thread", "tool": "TM-0600-P125", "source": "stock", "params": {
        "holes": [{ "xy": [X, 12.0], "radius": 3.4, "entry_z": 5.0, "floor_z": 0.0, "through": true }] } }));
    let radius = |job: &Job| {
        let op = model::operation_of(&job.world, &model::find_by_name(&job.world, "Mill").expect("the operation")).expect("params");
        let mut params = op.params.clone();
        if let OpParams::Thread { holes, .. } = &mut params {
            holes[0].radius = 3.4;
        }
        thread_callout_ops::take_thread_radii(&job.world, &op.src, None, &mut params);
        let OpParams::Thread { holes, .. } = &params else { panic!("a Thread") };
        holes[0].radius
    };
    assert!((radius(&job) - 3.323_437_5).abs() < 1e-9, "a second part with the callout: {}", radius(&job));
    job.ok("set_raw_stock_only", json!({ "on": true }));
    assert_eq!(radius(&job), 3.4, "the same model as raw stock only");
}
