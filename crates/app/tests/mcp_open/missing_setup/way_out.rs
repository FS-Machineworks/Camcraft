//! #8552: the refusal of a row whose setup is not in the document names a
//! step that the user can do, and that step ends the refusal. Before, it
//! said "move the entry (pattern folder, profile) to a setup that is", and
//! no command moves one of these three. An operation does move
//! (`SetOperationSetup`), so its text stays.
//! Gate map: covers app::posting (review), app::program_entry,
//! app::posting_pattern, app::sketch and app::commands::setup_op.
//! Provenance: our own block, our own numbers.

use super::refs::write_plate;
use super::{RECORDS, job, row, saved, write};
use crate::{Client, tmp_dir};
use camcraft_app::commands::{Command, DeleteEntity, DxfOptions, ImportDxf};
use camcraft_app::{posting, project, sketch, world::new_world};
use serde_json::{Value, json};
use std::path::Path;

const ENTRY: &str = "suppress the entry, or delete it and add it again";
const FOLDER: &str = "delete the pattern folder (its operations stay) and make it again";
const PROFILE: &str = "delete the profile and import or draw it again";

/// The edited file, open and generated.
fn open(dir: &Path, doc: &Value) -> Client {
    let mut c = Client::new();
    c.ok("open_project", json!({ "path": write(dir, "edited.camproj", doc) }));
    c.ok("generate", json!({ "name": "Finish" }));
    c
}

/// The post refuses, and its text ends `why` with the step `step`. The text
/// names no move: no command does one for these rows.
fn refused(c: &mut Client, dir: &Path, why: &str, step: &str) {
    let text = c.refused("post", json!({ "output": dir.join("out.nc"), "post": "Grbl 1.1" }));
    assert!(text.contains(&format!("{why} - {step}")), "{text}");
    assert!(!text.contains("move the"), "{text}");
}

fn posts(c: &mut Client, dir: &Path) {
    c.ok("post", json!({ "output": dir.join("out.nc"), "post": "Grbl 1.1" }));
}

#[test]
fn a_suppressed_entry_of_a_missing_setup_ends_the_refusal() {
    let dir = tmp_dir("missing-setup-way-entry");
    let mut c = job(&dir);
    let entry = c.ok("add_program_entry", json!({ "action": "program-stop", "after": "Finish" }));
    let key = entry["entry"].as_str().expect("the entry key").to_owned();
    let mut doc = saved(&mut c, &dir);
    row(&mut doc, &key)["entry"]["setup"] = json!("Gone");
    let mut c = open(&dir, &doc);
    refused(&mut c, &dir, &format!("{key}: its setup \"Gone\" is not in this document"), ENTRY);
    c.ok("edit_program_entry", json!({ "name": key, "suppressed": true }));
    posts(&mut c, &dir);
}

#[test]
fn a_pattern_folder_of_a_missing_setup_that_is_made_again_ends_the_refusal() {
    let dir = tmp_dir("missing-setup-way-folder");
    let folder = json!({
        "pattern": { "type": "linear", "dir": [1.0, 0.0], "count": 2, "spacing": 10.0 },
        "members": ["Finish"]
    });
    let mut c = job(&dir);
    let made = c.ok("create_pattern_folder", folder.clone());
    let key = made["key"].as_str().expect("the folder key").to_owned();
    let name = made["name"].as_str().expect("the folder label").to_owned();
    let mut doc = saved(&mut c, &dir);
    row(&mut doc, &key)["pattern"]["setup"] = json!("Gone");
    let mut c = open(&dir, &doc);
    refused(&mut c, &dir, &format!("{name}: its setup \"Gone\" is not in this document"), FOLDER);
    c.ok("delete_pattern_folder", json!({ "name": key }));
    c.ok("create_pattern_folder", folder);
    posts(&mut c, &dir);
}

/// No MCP tool deletes a profile, so this one runs the command that the
/// Delete of the window runs.
#[test]
fn a_profile_of_a_missing_setup_that_is_imported_again_ends_the_refusal() {
    let dir = tmp_dir("missing-setup-way-profile");
    let mut c = job(&dir);
    let dxf = write_plate(&dir);
    c.ok("import_dxf", json!({ "path": dxf, "name": "plate" }));
    c.ok("generate", json!({}));
    let mut doc = saved(&mut c, &dir);
    row(&mut doc, "plate")["sketch"]["setup"] = json!("Gone");
    let world = new_world();
    project::load(&world, &write(&dir, "edited.camproj", &doc)).expect("the whole file opens");
    let nc = dir.join("out.nc");
    let why = posting::post_setup(&world, &nc).expect_err("the profile names a gone setup");
    assert!(why.contains(&format!("plate: its setup \"Gone\" is not in this document - {PROFILE}")), "{why}");
    DeleteEntity::new(&world, "plate").expect("a profile can be deleted").apply(&world);
    ImportDxf::new(&world, None, Path::new(&dxf), &DxfOptions::default()).expect("the drawing imports again").apply(&world);
    assert_eq!(sketch::sketches(&world).len(), 1, "the profile is there again");
    posting::post_setup(&world, &nc).expect("the new profile is in a setup of the document");
}

/// The other refusal of the same rows, for a name with a control character,
/// names the same steps.
#[test]
fn an_entry_with_records_in_its_setup_name_gets_the_same_step() {
    let dir = tmp_dir("missing-setup-way-records");
    let mut c = job(&dir);
    let entry = c.ok("add_program_entry", json!({ "action": "program-stop", "after": "Finish" }));
    let key = entry["entry"].as_str().expect("the entry key").to_owned();
    let mut doc = saved(&mut c, &dir);
    row(&mut doc, &key)["entry"]["setup"] = json!(RECORDS);
    let mut c = open(&dir, &doc);
    refused(&mut c, &dir, "has a control character", ENTRY);
}

/// The guard: the text for an operation says "move", and the move works.
#[test]
fn an_operation_of_a_missing_setup_moves_as_its_refusal_says() {
    let dir = tmp_dir("missing-setup-way-operation");
    let mut doc = saved(&mut job(&dir), &dir);
    row(&mut doc, "Finish")["operation"]["setup"] = json!("Gone");
    let mut c = Client::new();
    c.ok("open_project", json!({ "path": write(&dir, "edited.camproj", &doc) }));
    let why = c.refused("generate", json!({ "name": "Finish" }));
    assert!(why.contains("is not in this document - move the operation to a setup that is"), "{why}");
    c.ok("set_operation_setup", json!({ "operation": "Finish", "setup": "Top" }));
    c.ok("generate", json!({ "name": "Finish" }));
    posts(&mut c, &dir);
}
