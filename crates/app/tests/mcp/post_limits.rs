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

/// #8341: a project and a library behind a link open as on `main`.
#[cfg(unix)]
#[test]
fn a_linked_project_and_library_open() {
    let dir = tempfile::tempdir().expect("temp dir");
    let project = dir.path().join("real.camproj");
    let world = camcraft_app::Session::new().world;
    camcraft_app::project::save(&world, &project).expect("save a project");
    let link = dir.path().join("link.camproj");
    std::os::unix::fs::symlink(&project, &link).expect("link the project");
    camcraft_app::project::load_noted(&world, &link).expect("a linked project opens");

    let library = dir.path().join("real.json");
    std::fs::write(&library, "not a library").expect("write library");
    let linked = dir.path().join("link.json");
    std::os::unix::fs::symlink(&library, &linked).expect("link the library");
    let read = |p: &std::path::Path| camcraft_app::fixture_library::load(p).map(|_| ()).map_err(|e| e.to_string());
    assert_eq!(read(&linked), read(&library), "a link gives the answer of its file");
}

const VALID: &str = "description = \"fine\";\nfunction onOpen() { writeln(\"%\"); }\n";

#[test]
fn a_slow_script_is_refused_alone_and_the_next_post_keeps_its_manifest() {
    let mut c = Client::new();
    let dir = tempfile::tempdir().expect("temp dir");
    c.server.set_user_posts_dir(dir.path().to_path_buf());
    let slow = "function f() { for (var i = 0; i < 900000; i++) {} }\nfor (var j = 0; j < 1000000; j++) f();\n";
    std::fs::write(dir.path().join("a-slow.cps"), slow).expect("write slow cps");
    std::fs::write(dir.path().join("b-valid.cps"), VALID).expect("write valid cps");

    let listed = c.ok("list_posts", json!({}));
    let rows = listed["user"].as_array().expect("user rows");
    assert!(rows[0]["problem"].as_str().is_some_and(|p| p.contains("evaluation limit")), "{}", rows[0]);
    assert_eq!(rows[1]["file"], json!("b-valid.cps"));
    assert_eq!(rows[1]["description"], json!("fine"), "{}", rows[1]);
    assert!(rows[1].get("problem").is_none(), "{}", rows[1]);
}

#[test]
fn files_past_the_scan_limit_are_listed_by_name_as_not_read() {
    let mut c = Client::new();
    let dir = tempfile::tempdir().expect("temp dir");
    c.server.set_user_posts_dir(dir.path().to_path_buf());
    let limit = camcraft_app::data_dir::MAX_SCAN_FILES;
    for i in 0..=limit {
        std::fs::write(dir.path().join(format!("p{i:04}.cps")), VALID).expect("write cps");
        std::fs::write(dir.path().join(format!("m{i:04}.mch")), "{}").expect("write mch");
    }

    let listed = c.ok("list_posts", json!({}));
    let rows = listed["user"].as_array().expect("user rows");
    assert_eq!(rows.len(), limit + 1, "no file goes missing");
    assert!(rows[..limit].iter().all(|r| r["description"] == json!("fine")), "each file within the limit is read");
    let last = &rows[limit];
    assert_eq!(last["file"], json!(format!("p{limit:04}.cps")), "the files are sorted before the limit");
    assert!(last["problem"].as_str().is_some_and(|p| p.contains("not read") && p.contains("256 files")), "{last}");

    let machines = camcraft_app::machine::library::scan_dir(dir.path());
    assert_eq!(machines.len(), limit + 1);
    let not_read = |e: &camcraft_app::machine::library::MachineEntry| e.refusals.iter().any(|r| r.rule.contains("not read"));
    assert_eq!(machines.iter().filter(|e| not_read(e)).count(), 1);
    assert_eq!(machines[limit].name, format!("m{limit:04}.mch"));
    assert!(not_read(&machines[limit]));
}

/// A folder of the largest shipped posts fits in the step limit of one listing.
#[test]
fn a_full_folder_of_shipped_posts_fits_the_listing_limit() {
    use camcraft_post::post::js::{limits, Script};
    let mut most = 0u64;
    for (name, _) in camcraft_app::posting::BUILTINS {
        let cps = camcraft_app::posting::builtin_post_text(name).expect("shipped post");
        let mut spent = 0u64;
        Script::load_metered(cps, &mut spent).expect("a shipped post loads");
        most = most.max(spent);
    }
    let files = u64::try_from(camcraft_app::data_dir::MAX_SCAN_FILES).expect("small");
    assert!(most.saturating_mul(files) < limits::LISTING_STEPS, "most steps of one shipped post: {most}");
}

#[test]
fn the_text_of_a_script_that_throws_is_marked_and_cleaned() {
    let mut c = Client::new();
    let source = "function onOpen() {\n  throw new Error(\"hostile\\x1b[31m\\nline\" + \"A\".repeat(2000));\n}\n";
    let got = c.ok("preview_post", json!({ "source": source, "sample": "Contour" }));
    assert_eq!(got["ok"], json!(false), "{got}");
    let error = &got["errors"][0];
    let msg = error["message"].as_str().expect("message");
    assert!(msg.starts_with("post script: [script message] "), "{msg:?}");
    assert!(!msg.chars().any(char::is_control) && msg.len() <= 560, "{msg:?}");
    assert_eq!(error["line"], json!(2), "the place comes from the full text: {error}");
}
