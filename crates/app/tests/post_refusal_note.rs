//! #6239: a refused post says that the NC file at the target path is still
//! the one of an earlier post. Pinned on the MCP `post` tool and on the
//! script verb `cam.post`: the refusal names the path, says nothing was
//! written, and the old file is byte for byte as it was.
//! Provenance: our own contract over the all-or-nothing write (#5852).
//!
//! Gate map: covers app::post_refusal_note, app::script::api (v_post),
//! app::mcp::post_tools (post), app::posting_write (write_all).

use camcraft_app::mcp::Server;
use serde_json::{json, Value};

const OLD: &str = "%\nO0001 (EARLIER POST)\nM30\n%\n";

fn call_error(server: &mut Server, name: &str, args: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } });
    let reply = server.handle(&msg).expect("request answered");
    let result = &reply["result"];
    assert_eq!(result["isError"], json!(true), "{name} should refuse: {reply}");
    result["content"][0]["text"].as_str().unwrap_or_default().to_owned()
}

/// An empty document has nothing to post, so the post is refused.
#[test]
fn the_mcp_post_refusal_names_the_path_and_the_old_file_stays() {
    let dir = tempfile::tempdir().expect("temp dir");
    let target = dir.path().join("job.nc");
    std::fs::write(&target, OLD).expect("earlier post");
    let mut server = Server::new();
    let why = call_error(&mut server, "post", json!({ "output": target.display().to_string() }));
    assert!(why.contains("no operations to post"), "the reason stays: {why}");
    assert!(why.contains(&target.display().to_string()), "the refusal names the target path: {why}");
    assert!(why.contains("unchanged, from an earlier post"), "it says the file is the earlier one: {why}");
    assert_eq!(std::fs::read_to_string(&target).expect("read"), OLD, "a refusal leaves the old file byte for byte");
    let entries = std::fs::read_dir(dir.path()).expect("list").count();
    assert_eq!(entries, 1, "a refusal leaves no temp file or backup beside it");
}

#[test]
fn the_script_post_error_says_the_same() {
    let dir = tempfile::tempdir().expect("temp dir");
    let target = dir.path().join("job.nc");
    std::fs::write(&target, OLD).expect("earlier post");
    let path = json!(target.display().to_string()).to_string();
    let out = camcraft_app::script::run(&format!("cam.post({{ to: {path} }})"));
    assert!(!out.ok, "the post is refused");
    let text = out.errors.join("\n");
    assert!(text.contains("no operations to post"), "{text}");
    assert!(text.contains(&target.display().to_string()), "{text}");
    assert!(text.contains("unchanged, from an earlier post"), "{text}");
    assert_eq!(std::fs::read_to_string(&target).expect("read"), OLD);
}

#[test]
fn a_refusal_with_no_old_file_does_not_call_a_file_old() {
    let dir = tempfile::tempdir().expect("temp dir");
    let target = dir.path().join("fresh.nc");
    let mut server = Server::new();
    let why = call_error(&mut server, "post", json!({ "output": target.display().to_string() }));
    assert!(why.contains("nothing was written to"), "{why}");
    assert!(!why.contains("earlier post"), "{why}");
    assert!(!target.exists(), "a refusal creates no file");
}
