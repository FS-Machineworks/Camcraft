//! #6374 (S6a): a drill, a tap and a thread mill on a replaced thread, to the
//! posted program. The thread mill cuts the nominal major diameter, not the
//! one that the wider tap-drill bore would give it. A program that cuts
//! another thread than the callout says is held by name. A modeled thread
//! that is not replaced still holds the post: no check is looser.
//! Provenance: our own pins over `testdata/models/plate/thread_plate.step`.

use std::path::Path;

use camcraft_app::commands::{History, ImportModel};
use camcraft_app::mcp::{LiveGate, LiveOptions, answer_live, answer_live_with};
use camcraft_app::modeled_threads::{self, Read};
use camcraft_app::operation::{OpParams, SrcRef};
use camcraft_app::thread_callouts_cmd::EditThreadCallouts;
use camcraft_app::world::new_world;
use camcraft_app::{model, thread_callout_ops};
use flecs_ecs::prelude::World;
use serde_json::{Value, json};

const X: f64 = 26.0;

struct Job {
    world: World,
    h: History,
    m8: u32,
    /// Each row that `generate` has answered so far (it lists the new ones only).
    rows: Vec<Value>,
}

impl Job {
    /// The plate in a block, with the tools for its M8x1.25 at x 26.
    fn new() -> Self {
        let world = new_world();
        let mut h = History::default();
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/models/plate/thread_plate.step");
        h.execute(&world, ImportModel::new(&path).expect("the plate reads").renamed("part"));
        let e = model::find_by_name(&world, "part").expect("the model");
        let Read::Record { record, .. } = modeled_threads::read(&world, &e) else { panic!("a record") };
        let m8 = record.threads.iter().find(|t| (t.found.axis_origin[0] - X).abs() < 0.01).expect("the M8").id;
        let mut job = Job { world, h, m8, rows: Vec::new() };
        job.ok("set_stock", json!({ "from_model": "part" }));
        for tool in ["DR-0680", "TAP-M8", "TM-0600-P125"] {
            job.ok("add_tool", json!({ "catalog": tool }));
        }
        job
    }

    fn call(&mut self, name: &str, args: Value) -> (bool, Value) {
        let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } });
        let reply: Value = serde_json::from_str(&answer_live(&self.world, &mut self.h, None, &line.to_string()).reply.expect("a reply")).expect("json");
        let failed = reply["result"]["isError"].as_bool().unwrap_or(true);
        let body = if failed { reply["result"]["content"][0]["text"].clone() } else { reply["result"]["structuredContent"].clone() };
        (failed, body)
    }

    fn ok(&mut self, name: &str, args: Value) -> Value {
        let (failed, body) = self.call(name, args);
        assert!(!failed, "{name}: {body}");
        body
    }

    fn replace(&mut self) {
        EditThreadCallouts::replace(&self.world, "part", &[self.m8]).expect("replaced").run(&mut self.h, &self.world);
    }

    /// One operation on the hole of the M8, picked on its wall.
    fn op(&mut self, kind: &str, tool: &str, name: &str) {
        self.ok("add_operation", json!({ "kind": kind, "tool": tool, "source": "part", "name": name }));
        self.ok("add_picked_hole", json!({ "name": name, "at": [X + 3.4, 12.0, 2.5] }));
    }

    fn generate(&mut self, name: &str) -> Value {
        let g = self.ok("generate", json!({}));
        self.rows.retain(|r| r["name"] != json!(name));
        self.rows.extend(g["generated"].as_array().expect("rows").iter().cloned());
        self.rows.iter().rev().find(|r| r["name"] == json!(name)).cloned().unwrap_or_else(|| panic!("no row {name}: {g} / {:?}", self.rows))
    }

    /// The posted program, or why the post was refused.
    fn post(&mut self, tag: &str) -> Result<String, String> {
        let out = std::env::temp_dir().join(format!("camcraft-6374-{tag}-{}.nc", std::process::id()));
        let _ = std::fs::remove_file(&out);
        let args = json!({ "output": out.display().to_string(), "post": "Haas" });
        let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "post", "arguments": args.clone() } });
        let options = LiveOptions { gate: LiveGate::allow_once("post", args), ..LiveOptions::default() };
        let reply: Value = serde_json::from_str(&answer_live_with(&self.world, &mut self.h, None, &line.to_string(), &options).reply.expect("a reply")).expect("json");
        let failed = reply["result"]["isError"].as_bool().unwrap_or(true);
        let body = if failed { reply["result"]["content"][0]["text"].clone() } else { reply["result"]["structuredContent"].clone() };
        if failed {
            assert!(!out.exists(), "a refused post writes nothing");
            return Err(body.to_string());
        }
        let nc = std::fs::read_to_string(&out).expect("posted");
        let _ = std::fs::remove_file(&out);
        Ok(nc)
    }

    /// The post clause, after every operation is generated again (a stale or
    /// ungenerated program is refused by the post itself, so it names nothing).
    fn held(&mut self) -> Vec<String> {
        let (_, body) = self.call("generate", json!({}));
        assert!(!body.to_string().contains("could not generate"), "{body}");
        thread_callout_ops::problems(&self.world)
    }
}

#[test]
fn a_drill_and_a_tap_on_a_replaced_thread_post() {
    let mut job = Job::new();
    job.replace();
    job.op("Drill", "DR-0680", "Open");
    job.op("Drill", "TAP-M8", "Tap");
    assert_eq!(job.generate("Open")["status"], json!("ok"));
    assert!(job.held().is_empty(), "{:?}", job.held());
    let nc = job.post("tap").expect("the program posts");
    assert!(nc.contains("G84"), "a rigid tap: {nc}");
}

#[test]
fn a_thread_mill_on_a_replaced_thread_takes_the_nominal_size_and_stays_under_the_gouge_law() {
    let mut job = Job::new();
    job.replace();
    job.op("Drill", "DR-0680", "Open");
    job.op("Thread", "TM-0600-P125", "Mill");
    let e = model::find_by_name(&job.world, "Mill").expect("the operation");
    let OpParams::Thread { holes, .. } = model::operation_of(&job.world, &e).expect("the operation").params else { panic!("a Thread") };
    assert!((holes[0].radius - (8.0 - 1.0825 * 1.25) / 2.0).abs() < 1e-9, "the basic minor radius, not the bore: {}", holes[0].radius);
    // The program generates, and the solid law refuses it: the wall of the bore is accepted, but the
    // law does not yet prove the faces that the bore opens through (#7298 for the exit face; for both
    // faces, the declared radius is not the one of the bore). A refusal: nothing is loosened.
    let row = job.generate("Mill");
    assert_eq!(row["status"], json!("unsafe"), "{row}");
    let why = job.post("mill").expect_err("the gouge law holds the post");
    assert!(why.contains("cuts past the finish surface"), "{why}");
    assert!(job.held().is_empty(), "the callout clause has nothing to say about the nominal size: {:?}", job.held());
    // The hole list of a detection says the same.
    let d = job.ok("detect_holes", json!({ "model": "part" }));
    let group = d["groups"].as_array().expect("groups").iter().position(|g| g["holes"].as_array().expect("holes").iter().any(|h| (h["xy"][0].as_f64().expect("x") - X).abs() < 0.01)).expect("the group");
    job.ok("detect_holes", json!({ "model": "part", "create": [group], "operations": [{ "kind": "Thread", "tool": "TM-0600-P125", "name": "Group" }] }));
    assert!(job.held().is_empty(), "{:?}", job.held());
}

#[test]
fn the_same_program_on_the_modeled_thread_is_still_held() {
    let mut job = Job::new();
    job.op("Drill", "DR-0680", "Open");
    job.op("Thread", "TM-0600-P125", "Mill");
    assert_eq!(job.generate("Mill")["status"], json!("unsafe"));
    let why = job.post("modeled").expect_err("held");
    assert!(why.contains("gouge") || why.contains("finish surface"), "{why}");
    job.replace();
    assert_ne!(job.ok("verify", json!({}))["ok"], json!(true), "the paths of the modeled thread are stale");
    // Regenerated on the bore, the program is held as well (see the test above): the replacement opens no way past a check.
    let _ = job.call("generate", json!({})); // refused at generation or blocked by a finding
    job.post("after").expect_err("a replaced thread loosens no law");
    EditThreadCallouts::restore(&job.world, "part", &[job.m8]).expect("restored").run(&mut job.h, &job.world);
    // Put back, the modeled thread refuses the program again: at generation or by a blocking finding.
    let (failed, body) = job.call("generate", json!({}));
    let blocked = failed || body["generated"].as_array().is_some_and(|rows| rows.iter().any(|r| r["name"] == json!("Mill") && r["status"] != json!("ok")));
    assert!(blocked, "put back, it is held again: {body}");
}

#[test]
fn a_tool_for_another_thread_is_held_by_name() {
    let held = |patch: Value| {
        let mut job = Job::new();
        job.replace();
        job.ok("edit_tool", json!({ "name": "TAP-M8", "patch": patch }));
        job.op("Drill", "DR-0680", "Open");
        job.op("Drill", "TAP-M8", "Tap");
        (job.held().join("\n"), job.post("wrong"))
    };
    let (why, post) = held(json!({ "pitch": 1.0 }));
    assert!(why.contains("Tap: cuts a 8.000 x 1.0000 mm right-hand thread") && why.contains("callout on 'part' is M8x1.25"), "{why}");
    let post = post.expect_err("held");
    assert!(post.contains("thread callout"), "{post}");
    assert!(held(json!({ "thread_hand": "left" })).0.contains("left-hand thread"));
    assert!(held(json!({ "diameter": 8.1 })).0.contains("8.100"));
    assert!(held(json!({ "pitch": 1.25 })).0.is_empty(), "the right tap is not held");
    assert!(held(json!({ "pitch": 1.3 })).0.contains("1.3000"), "a pitch 0.05 mm off is another thread");
    assert!(held(json!({ "pitch": 1.2505 })).0.is_empty(), "the round-off of a tool record is not");
}

#[test]
fn a_thread_mill_that_reads_the_bore_as_the_minor_is_held_by_name() {
    let mut job = Job::new();
    job.replace();
    job.op("Drill", "DR-0680", "Open");
    job.op("Thread", "TM-0600-P125", "Mill");
    let hole = |r: f64| json!({ "name": "Mill", "params": { "holes": [{ "xy": [X, 12.0], "radius": r, "entry_z": 5.0, "floor_z": 0.0, "through": true }] } });
    job.ok("edit_operation", hole(3.4));
    let why = job.held().join("\n");
    assert!(why.contains("cuts a 8.153 x 1.2500 mm"), "{why}");
    job.ok("edit_operation", hole(3.3234375));
    assert!(job.held().is_empty(), "{:?}", job.held());
    job.ok("edit_operation", json!({ "name": "Mill", "params": { "hand": "left" } }));
    assert!(job.held().join("\n").contains("left-hand"), "{:?}", job.held());
    // Beside the thread, on the plain hole, the callout says nothing.
    job.ok("edit_operation", json!({ "name": "Mill", "params": { "holes": [{ "xy": [42.0, 12.0], "radius": 3.4, "entry_z": 5.0, "floor_z": 0.0, "through": true }] } }));
    assert!(job.held().is_empty(), "{:?}", job.held());
}

/// The thread mill on the callout hole with `params` laid over it, and what the callout clause says.
fn clause(params: Value) -> Vec<String> {
    let mut job = Job::new();
    job.replace();
    job.op("Thread", "TM-0600-P125", "Mill");
    job.ok("edit_operation", json!({ "name": "Mill", "params": params }));
    thread_callout_ops::problems(&job.world)
}

#[test]
fn a_thread_with_two_starts_or_another_form_is_held_though_its_size_fits() {
    let two = clause(json!({ "thread_starts": 2 })).join("\n");
    assert!(two.contains("a multi-start thread") && two.contains("M8x1.25"), "{two}");
    // A 55 degree mill on the hole that gives it the 8 mm major diameter: only the form is wrong.
    let mut job = Job::new();
    job.replace();
    job.ok("edit_tool", json!({ "name": "TM-0600-P125", "patch": { "thread_form": "whitworth55", "tip_angle": 55.0 } }));
    job.op("Thread", "TM-0600-P125", "Mill");
    let r = 4.0 - camcraft_app::machining2d::ThreadForm::Whitworth55.depth(1.25, false);
    job.ok("edit_operation", json!({ "name": "Mill", "params": { "holes": [{ "xy": [X, 12.0], "radius": r, "entry_z": 5.0, "floor_z": 0.0, "through": true }] } }));
    let form = thread_callout_ops::problems(&job.world).join("\n");
    assert!(form.contains("another thread form"), "{form}");
}

#[test]
fn a_hole_on_the_axis_above_or_below_the_thread_is_not_its_hole() {
    let at = |entry: f64, floor: f64| clause(json!({ "holes": [{ "xy": [X, 12.0], "radius": 3.4, "entry_z": entry, "floor_z": floor, "through": true }] }));
    assert_eq!(at(12.0, 5.0), Vec::<String>::new(), "it ends where the thread starts");
    assert_eq!(at(0.0, -6.0), Vec::<String>::new(), "it starts where the thread ends");
    assert_eq!(at(12.0, 4.0).len(), 1, "it shares 1 mm with the thread");
}

#[test]
fn an_external_thread_is_not_the_thread_of_the_hole() {
    let mut job = Job::new();
    job.replace();
    job.op("Thread", "TM-0600-P125", "Mill");
    let hole = json!([{ "xy": [X, 12.0], "radius": 3.4, "entry_z": 5.0, "floor_z": 0.0, "through": true }]);
    job.ok("edit_operation", json!({ "name": "Mill", "params": { "holes": hole } }));
    assert_eq!(thread_callout_ops::problems(&job.world).len(), 1, "the internal thread is held");
    job.ok("edit_operation", json!({ "name": "Mill", "params": { "external": true } }));
    assert_eq!(thread_callout_ops::problems(&job.world), Vec::<String>::new());
    // And the boss keeps its own radius.
    let e = model::find_by_name(&job.world, "Mill").expect("the operation");
    let mut params = model::operation_of(&job.world, &e).expect("the operation").params;
    thread_callout_ops::take_thread_radii(&job.world, &SrcRef::Entity("part".to_owned()), None, &mut params);
    let OpParams::Thread { holes, external: true, .. } = params else { panic!("an external Thread") };
    assert_eq!(holes[0].radius, 3.4);
}
