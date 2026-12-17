//! #6374 (S6b): `replace_threads` and `restore_threads` over MCP, as an agent
//! uses them: import, list, replace, detect the holes, generate, post. The
//! answers say that the model changed and which operation cuts each thread.
//! Provenance: our own pins over `testdata/models/plate/thread_plate.step`.
//!
//! Part of the `mcp` suite; its Gate map is in `tests/mcp.rs`.

use std::path::Path;

use crate::Client;
use serde_json::{Value, json};

fn plate() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/models/plate/thread_plate.step").display().to_string()
}

fn imported() -> Client {
    let mut c = Client::new();
    c.ok("import_model", json!({ "path": plate(), "name": "part" }));
    c
}

fn thread(d: &Value, label: &str) -> Value {
    d["threads"].as_array().expect("threads").iter().find(|t| t["label"] == json!(label)).cloned().unwrap_or_else(|| panic!("no {label}: {d}"))
}

fn id(c: &mut Client, label: &str) -> u64 {
    thread(&c.ok("list_threads", json!({ "model": "part" })), label)["id"].as_u64().expect("an id")
}

#[test]
fn the_steps_of_the_tool_text_lead_to_a_posted_thread() {
    let mut c = imported();
    let m8 = id(&mut c, "M8x1.25");
    let done = c.ok("replace_threads", json!({ "model": "part", "threads": [m8] }));
    assert_eq!(done["replaced"], json!([{ "id": m8, "thread": "M8x1.25", "tap_drill_mm": 6.8 }]), "{done}");
    assert!(done["note"].as_str().is_some_and(|n| n.contains("The model changed") && n.contains("must cut the thread")), "{done}");
    let row = thread(&done, "M8x1.25");
    assert_eq!((row["state"].as_str(), row["replaceable"].as_bool()), (Some("replaced"), Some(false)), "{row}");
    assert_eq!(row["replaced"]["cut_by"], json!([]), "no operation cuts it yet: {row}");
    assert_eq!(thread(&done, "M6x1")["replaced"], Value::Null);
    assert_eq!(thread(&done, "M6x1")["replaceable"], json!(true), "the other thread can still follow");

    c.ok("set_stock", json!({ "box": { "dx": 70.0, "dy": 24.0, "dz": 10.0 }, "origin": [35.0, 12.0, 0.0] }));
    for tool in ["DR-0680", "TAP-M8"] {
        c.ok("add_tool", json!({ "catalog": tool }));
    }
    for (tool, name) in [("DR-0680", "Open"), ("TAP-M8", "Tap")] {
        c.ok("add_operation", json!({ "kind": "Drill", "tool": tool, "source": "part", "name": name }));
        c.ok("add_picked_hole", json!({ "name": name, "at": [29.4, 12.0, 5.0] }));
    }
    let generated = c.ok("generate", json!({}));
    for r in generated["generated"].as_array().expect("rows") {
        assert_eq!(r["status"], json!("ok"), "{generated}");
        assert_eq!(r["modeled_thread_notes"][0]["replaced"], json!(true), "{generated}");
    }
    let listed = thread(&c.ok("list_threads", json!({ "model": "part" })), "M8x1.25");
    assert_eq!(listed["replaced"]["cut_by"], json!(["Tap"]), "the drill cuts no thread: {listed}");
    let d = c.ok("detect_holes", json!({ "model": "part" }));
    assert_eq!(thread(&d, "M8x1.25")["replaced"], json!(true), "{d}");
    assert_eq!(thread(&d, "M6x1")["replaced"], json!(false), "{d}");
    let out = std::env::temp_dir().join(format!("camcraft-6374-mcp-{}.nc", std::process::id()));
    c.ok("post", json!({ "output": out.display().to_string(), "post": "Haas" }));
    let nc = std::fs::read_to_string(&out).expect("posted");
    let _ = std::fs::remove_file(&out);
    assert!(nc.contains("G84"), "{nc}");
}

#[test]
fn a_refusal_is_named_and_replaces_none_and_a_restore_is_one_step() {
    let mut c = imported();
    let (m6, left) = (id(&mut c, "M6x1"), id(&mut c, "M8x1.25 LH"));
    let before = c.ok("list_threads", json!({ "model": "part" }));
    let (failed, why) = c.call("replace_threads", json!({ "model": "part", "threads": [m6, left] }));
    assert!(failed && why.as_str().is_some_and(|w| w.contains("M8x1.25 LH") && w.contains("left-hand thread")), "{why}");
    for bad in [json!([]), json!(["0"]), json!([-1]), json!(m6)] {
        let (failed, why) = c.call("replace_threads", json!({ "model": "part", "threads": bad }));
        assert!(failed, "{why}");
    }
    assert!(c.call("replace_threads", json!({ "model": "gone", "threads": [m6] })).0);
    assert_eq!(c.ok("list_threads", json!({ "model": "part" })), before, "nothing changed");
    c.ok("replace_threads", json!({ "model": "part", "threads": [m6] }));
    let (failed, why) = c.call("detect_threads", json!({ "model": "part" }));
    assert!(failed && why.as_str().is_some_and(|w| w.contains("restore_threads")), "{why}");
    let back = c.ok("restore_threads", json!({ "model": "part", "threads": [m6] }));
    assert_eq!(back["threads"], before["threads"], "{back}");
    c.ok("undo", json!({}));
    assert_eq!(thread(&c.ok("list_threads", json!({ "model": "part" })), "M6x1")["state"], json!("replaced"));
    c.ok("undo", json!({}));
    assert_eq!(c.ok("list_threads", json!({ "model": "part" })), before);
}

#[test]
fn an_update_from_the_file_says_that_the_callouts_went() {
    let mut c = imported();
    let m6 = id(&mut c, "M6x1");
    c.ok("replace_threads", json!({ "model": "part", "threads": [m6] }));
    let again = c.ok("import_model", json!({ "path": plate(), "name": "part" }));
    assert_eq!(again["thread_callouts_removed"], json!(1), "{again}");
    assert_eq!(thread(&c.ok("list_threads", json!({ "model": "part" })), "M6x1")["state"], json!("ready"));
}
