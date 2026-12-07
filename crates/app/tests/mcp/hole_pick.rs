//! #6098: `add_picked_hole` / `remove_picked_hole` - one hole in or out
//! of a Drill or Thread hole list by a point on its round wall or round
//! edge, on the public STEP part `testdata/models/Milling-test.step`. The
//! picked hole is the recognised hole exactly (centre, axis, diameter from
//! recognition, never from the point); a point on no hole is refused by
//! name; each pick is one undo step; and a committed example project
//! generates and posts the same program after a pick and its undo.
//!
//! Gate map: covers app::mcp::hole_pick_tools, app::operation::hole_pick.

use super::{tmp_dir, Client};
use serde_json::{json, Value};

const STEP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/models/Milling-test.step");
/// The committed hole-work example plate: seven round holes.
const PLATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/catalog/2d/hole-work/model/hole-work.obj");

fn milling_test(kind: &str, detect: bool) -> (Client, String) {
    part(STEP, kind, detect)
}

fn part(path: &str, kind: &str, detect: bool) -> (Client, String) {
    let mut c = Client::new();
    c.request("initialize", json!({ "protocolVersion": "2025-06-18" }));
    let model = c.ok("import_model", json!({ "path": path }))["model"].as_str().expect("the model's name").to_owned();
    let tool = if kind == "thread" { "TMS-0600-P050-150" } else { "DR-0400" };
    c.ok("add_tool", json!({ "catalog": tool }));
    c.ok("add_operation", json!({ "kind": kind, "tool": tool, "source": model, "name": "H1" }));
    if detect {
        c.ok("detect_holes", json!({ "name": "H1" }));
    }
    (c, model)
}

fn holes(c: &mut Client, key: &str) -> Vec<Value> {
    let job = c.ok("get_job", json!({}));
    let op = job["operations"].as_array().and_then(|o| o.iter().find(|o| o["name"] == "H1")).cloned().expect("H1");
    op["params"][key]["holes"].as_array().cloned().unwrap_or_default()
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().expect("a number")
}

/// A point on the hole's wall, half way down, on its +X side.
fn wall_point(h: &Value) -> Value {
    let (x, y) = (h["xy"][0].as_f64().expect("x"), h["xy"][1].as_f64().expect("y"));
    json!([x + num(h, "radius"), y, 0.5 * (num(h, "entry_z") + num(h, "floor_z"))])
}

/// A point on the hole's round edge at its mouth, on its -Y side.
fn rim_point(h: &Value) -> Value {
    let (x, y) = (h["xy"][0].as_f64().expect("x"), h["xy"][1].as_f64().expect("y"));
    json!([x, y - num(h, "radius"), num(h, "entry_z")])
}

fn sorted(mut v: Vec<Value>) -> Vec<String> {
    let mut s: Vec<String> = v.drain(..).map(|h| h.to_string()).collect();
    s.sort();
    s
}

#[test]
fn a_detected_list_drops_one_picked_hole_and_takes_it_back_in_one_undo_step_each() {
    let (mut c, model) = milling_test("drill", true);
    let all = holes(&mut c, "drill");
    assert!(!all.is_empty(), "Milling-test.step has holes to pick");
    let first = all[0].clone();

    let out = c.ok("remove_picked_hole", json!({ "name": "H1", "at": wall_point(&first), "model": model }));
    assert_eq!(out["added"], json!(false), "{out}");
    assert_eq!(out["hole"]["number"], json!(1), "{out}");
    assert_eq!(out["holes"], json!(all.len() - 1), "{out}");
    assert_eq!(holes(&mut c, "drill"), all[1..].to_vec(), "only the picked hole left the list");

    let why = c.refused("remove_picked_hole", json!({ "name": "H1", "at": wall_point(&first) }));
    assert!(why.contains("no hole of the list"), "{why}");

    let back = c.ok("add_picked_hole", json!({ "name": "H1", "at": rim_point(&first), "model": model }));
    assert_eq!(back["added"], json!(true), "{back}");
    assert_eq!(back["hole"]["axis"], json!([0.0, 0.0, 1.0]), "{back}");
    assert_eq!(sorted(holes(&mut c, "drill")), sorted(all.clone()), "the picked hole is the detected hole exactly");

    let twice = c.refused("add_picked_hole", json!({ "name": "H1", "at": wall_point(&first) }));
    assert!(twice.contains("already in the list"), "{twice}");

    c.ok("undo", json!({}));
    c.ok("undo", json!({}));
    assert_eq!(holes(&mut c, "drill"), all, "two undos restore the detected list");
}

#[test]
fn an_empty_drill_and_thread_list_takes_one_and_several_picked_holes() {
    for (path, kind, key) in [(STEP, "drill", "drill"), (STEP, "thread", "thread"), (PLATE, "drill", "drill"), (PLATE, "thread", "thread")] {
        let (mut d, _) = part(path, "drill", true);
        let all = holes(&mut d, "drill");
        assert!(path == STEP || all.len() > 1, "the plate has several holes");
        let (mut c, model) = part(path, kind, false);
        assert!(holes(&mut c, key).is_empty(), "{kind}: no hole before a pick");
        for (i, h) in all.iter().enumerate() {
            let out = c.ok("add_picked_hole", json!({ "name": "H1", "at": wall_point(h), "model": model }));
            assert_eq!(out["hole"]["number"], json!(i + 1), "{kind}: {out}");
            assert_eq!(out["hole"]["diameter"].as_f64(), Some(2.0 * num(h, "radius")), "{kind}: the diameter is the recognised one");
        }
        assert_eq!(holes(&mut c, key), all, "{kind}: the picked list is the detected list");
    }
}

#[test]
fn a_pick_on_no_hole_or_on_another_model_is_refused_by_name_and_changes_nothing() {
    let (mut c, model) = milling_test("drill", true);
    let all = holes(&mut c, "drill");
    let h = &all[0];
    let centre = json!([h["xy"][0], h["xy"][1], num(h, "floor_z")]);
    let why = c.refused("add_picked_hole", json!({ "name": "H1", "at": centre, "model": model }));
    assert!(why.contains("on no round Z-axis hole"), "{why}");
    let far = json!([1.0e4, 1.0e4, 0.0]);
    let why = c.refused("add_picked_hole", json!({ "name": "H1", "at": far }));
    assert!(why.contains("on no round Z-axis hole"), "{why}");
    let why = c.refused("add_picked_hole", json!({ "name": "H1", "at": wall_point(h), "model": "no such model" }));
    assert!(why.contains("not the source"), "{why}");
    let why = c.refused("add_picked_hole", json!({ "name": "H1", "at": [0.0, f64::MAX, 0.0] }));
    assert!(why.contains("no round") || why.contains("finite"), "{why}");
    assert_eq!(holes(&mut c, "drill"), all, "a refusal changes nothing");
}

/// A committed example (`examples/catalog/2d/hole-work`) loads with its
/// hole lists as saved, and a removed picked hole plus its undo posts the
/// very program it posted before.
#[test]
fn the_hole_work_example_posts_the_same_program_after_a_pick_and_its_undo() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/catalog/2d/hole-work/hole-work.camproj");
    let dir = tmp_dir("hole-pick-example");
    let mut c = Client::new();
    c.request("initialize", json!({ "protocolVersion": "2025-06-18" }));
    c.ok("open_project", json!({ "path": path, "read_only": true }));
    let post = |c: &mut Client, tag: &str| -> String {
        c.ok("generate", json!({}));
        let nc = dir.join(format!("{tag}.nc"));
        c.ok("post", json!({ "output": nc.display().to_string(), "post": "Fanuc" }));
        std::fs::read_to_string(&nc).expect("the program is written")
    };
    let before = post(&mut c, "before");
    let before_job = c.ok("get_job", json!({}));
    let params = |job: &Value| -> Vec<Value> { job["operations"].as_array().map(|o| o.iter().map(|o| o["params"].clone()).collect()).unwrap_or_default() };
    let op = before_job["operations"].as_array().and_then(|o| o.iter().find(|o| o["params"]["drill"]["holes"].as_array().is_some_and(|h| h.len() > 1))).cloned().expect("a Drill with several holes");
    let name = op["name"].as_str().expect("a name").to_owned();
    let h = op["params"]["drill"]["holes"][0].clone();
    let out = c.ok("remove_picked_hole", json!({ "name": name, "at": wall_point(&h) }));
    assert_eq!(out["added"], json!(false), "{out}");
    c.ok("undo", json!({}));
    assert_eq!(params(&c.ok("get_job", json!({}))), params(&before_job), "the undo restores the saved parameters");
    assert_eq!(post(&mut c, "after"), before, "the same program after a pick and its undo");
    let _ = std::fs::remove_dir_all(&dir);
}
