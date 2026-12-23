//! #8341: MCP post limits on oversized user files and unmarked script text.
//!
//! Gate map: covers app::post_store, app::mcp::post_tools, app::posting_refusal,
//! app::post_preview.

use crate::Client;
use serde_json::json;

#[test]
fn list_posts_refuses_oversized_user_post_by_byte_limit() {
    let mut c = Client::new();
    let dir = tempfile::tempdir().expect("temp dir");
    c.server.set_user_posts_dir(dir.path().to_path_buf());
    let path = dir.path().join("huge.cps");
    let over = camcraft_post::data_dir::MAX_BYTES as usize + 1;
    let mut body = String::from("description = \"huge\";\nfunction onOpen() { writeln(\"%\"); }\n");
    body.push_str(&" ".repeat(over.saturating_sub(body.len()) + 1));
    std::fs::write(&path, body).expect("write huge cps");

    let listed = c.ok("list_posts", json!({}));
    let row = &listed["user"][0];
    let problem = row["problem"].as_str().unwrap_or("");
    assert!(
        problem.contains("byte limit") || problem.contains("too large") || problem.contains("exceeds"),
        "expected byte-limit refusal on oversized user post, got: {row}"
    );
}

#[test]
fn preview_post_marks_and_sanitizes_script_warnings() {
    let mut c = Client::new();
    let source = "function onOpen() {\n  message(\"hostile\\x1b[31m\\nline\");\n  writeln(\"%\");\n}\n";
    let got = c.ok("preview_post", json!({ "source": source, "sample": "Contour" }));
    assert_eq!(got["ok"], json!(true), "{got}");
    let warnings = got["warnings"].as_array().expect("warnings array");
    let msg = warnings[0].as_str().expect("warning string");
    assert!(msg.starts_with("[script message] "), "must mark script text: {msg:?}");
    assert!(!msg.chars().any(char::is_control), "must strip control chars: {msg:?}");

    let long_src = "function onOpen() {\n  message(\"A\".repeat(2000));\n  writeln(\"%\");\n}\n";
    let long = c.ok("preview_post", json!({ "source": long_src, "sample": "Contour" }));
    let lmsg = long["warnings"][0].as_str().expect("long warning");
    assert!(lmsg.starts_with("[script message] "), "{lmsg}");
    assert!(lmsg.len() <= 540, "script warning should be bounded: {}", lmsg.len());
}

#[test]
fn list_posts_sanitizes_control_characters_in_user_manifest() {
    let mut c = Client::new();
    let dir = tempfile::tempdir().expect("temp dir");
    c.server.set_user_posts_dir(dir.path().to_path_buf());
    std::fs::write(
        dir.path().join("ctrl.cps"),
        "description = \"bad\\x1b[31m\\npost\";\nfunction onOpen() { writeln(\"%\"); }\n",
    )
    .expect("write cps");

    let listed = c.ok("list_posts", json!({}));
    let desc = listed["user"][0]["description"].as_str().expect("description");
    assert!(!desc.chars().any(char::is_control), "{desc:?}");
    assert!(desc.contains("bad"), "{desc:?}");
}

#[test]
fn oversized_app_libraries_and_project_files_are_refused() {
    let dir = tempfile::tempdir().expect("temp dir");

    let huge_proj = dir.path().join("huge.camproj");
    std::fs::File::create(&huge_proj)
        .expect("create proj")
        .set_len(camcraft_app::data_dir::MAX_PROJECT_BYTES + 1)
        .expect("set_len proj");
    let world = flecs_ecs::prelude::World::new();
    let err = camcraft_app::project::load_noted(&world, &huge_proj)
        .expect_err("oversized project refused")
        .to_string();
    assert!(err.contains("byte limit"), "{err}");

    let huge_mch = dir.path().join("huge.mch");
    std::fs::File::create(&huge_mch)
        .expect("create mch")
        .set_len(camcraft_app::data_dir::MAX_BYTES + 1)
        .expect("set_len mch");
    let scanned = camcraft_app::machine::library::scan_dir(dir.path());
    assert_eq!(scanned.len(), 1);
    assert!(
        scanned[0].refusals.iter().any(|r| r.rule.contains("byte limit")),
        "{:?}",
        scanned[0].refusals
    );

    let huge_lib = dir.path().join("huge.json");
    std::fs::File::create(&huge_lib)
        .expect("create lib")
        .set_len(camcraft_app::data_dir::MAX_LIBRARY_BYTES + 1)
        .expect("set_len lib");
    let f_err = camcraft_app::fixture_library::load(&huge_lib)
        .expect_err("oversized fixture library refused")
        .to_string();
    assert!(f_err.contains("byte limit"), "{f_err}");
    let c_err = camcraft_app::component_library::store::load(&huge_lib)
        .expect_err("oversized component library refused");
    assert!(c_err.contains("byte limit"), "{c_err}");
}
