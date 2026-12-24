//! #8606: `verify` says no where only the post refused: one work offset for
//! two placements, and a post that does not serve the machine kind. Each
//! case asks both doors, and the case beside it that posts.
//! Gate map: covers app::posting (doors, mounts, preview, wcs_slot, serves),
//! app::lathe_voice and app::mcp (verify).
//! Provenance: our own block, our own numbers.

use super::verify_door::{doors, named};
use super::job;
use crate::{Client, tmp_dir};
use serde_json::json;
use std::path::Path;

/// The job with a second setup that has its zero in a different corner.
fn two_setups(dir: &Path) -> Client {
    let mut c = job(dir);
    c.ok("add_setup", json!({ "name": "Second" }));
    c.ok("fit_stock", json!({ "sides": [0, 0, 0, 0, 0, 0] }));
    c.ok("set_wcs", json!({ "stock_point": { "x": "max", "y": "min", "z": "max" } }));
    let params = json!({ "stepover": 5.0, "waterlines": false, "feed": 1000.0, "plunge_feed": 300.0,
        "clearance_z": 25.0, "retract_z": null, "top_z": 0.0, "bottom_z": -2.0 });
    c.ok("add_operation", json!({ "kind": "finish3d", "tool": "ball", "source": "part", "name": "Again", "params": params }));
    c
}

#[test]
fn verify_names_one_work_offset_for_two_placements() {
    let dir = tmp_dir("verify-post-offset");
    let mut c = two_setups(&dir);
    let (verify, why) = doors(&mut c, &dir);
    let text = "both post at G54 from different placements";
    assert!(why.is_some_and(|w| w.contains(text)));
    named(&verify, "shared_offset_word", text);
    // One file for each setup, or for each operation, has one zero: no hold.
    for one in [json!({ "between_setups": "file-per-setup" }), json!({ "between_setups": "pause", "per_op": true })] {
        c.ok("set_post_options", one.clone());
        let verify = c.ok("verify", json!({}));
        assert_eq!(verify["ok"], json!(true), "{one}: {verify:#}");
    }
}

/// The document's own post is judged. It starts with the Grbl post.
#[test]
fn verify_names_a_mill_post_on_a_turning_machine() {
    let dir = tmp_dir("verify-post-serves");
    let mut c = job(&dir);
    c.ok("load_machine", json!({ "path": concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/machines/lathe.mch") }));
    let (verify, why) = doors(&mut c, &dir);
    assert!(why.is_some());
    named(&verify, "post_serves", "post Grbl 1.1 does not serve");
}

/// A lathe post turns the work at the speed of the mill tool. Nothing but
/// the post says it: the job has no turning machine.
#[test]
fn verify_names_a_mill_operation_in_a_lathe_post() {
    let dir = tmp_dir("verify-post-lathe");
    let mut c = job(&dir);
    c.ok("select_post", json!({ "post": "Haas Lathe" }));
    c.ok("generate", json!({}));
    let verify = c.ok("verify", json!({}));
    // `doors` names the Grbl post. This is the post of the document.
    let (refused, body) = c.call("post", json!({ "output": dir.join("out.nc") }));
    let text = "would be posted on the work spindle";
    assert!(refused && body.as_str().is_some_and(|b| b.contains(text)), "{body}");
    assert_eq!(verify["ok"], json!(false));
    named(&verify, "post_serves", text);
}
