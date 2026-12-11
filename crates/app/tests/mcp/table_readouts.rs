//! #6539: two readouts that said more than the data holds. The machine
//! table's underside is a slab of a million mm that the collision law uses;
//! it is no travel limit, so the readout says "not stated" for it and keeps
//! the table's top Z (the machine file's Z travel minimum). And
//! `faces_total` counts mesh planes, so `list_features` says that, and gives
//! the facet count beside it.
//! Provenance: our own tools over a machine file and a cylinder that the
//! test writes.
//!
//! Gate map: covers app::mcp (setup_tools load_machine, fixture_tools
//! get_fixture_findings, features list_features).

use super::common::solid_part::{circle, plate};
use super::{Client, tmp_dir};
use serde_json::{Value, json};

const PICOMAX: &str = "Fehlmann Picomax 55 (iTNC 530)";

fn assert_table(t: &Value) {
    assert!(t["min"][2].is_null(), "the underside depth is not a travel limit: {t}");
    assert_eq!(t["underside"], json!("not stated"), "{t}");
    // X and Y span and the top Z are the machine file's own numbers.
    assert_eq!(t["min"][0], json!(-500.0), "{t}");
    assert_eq!(t["max"][0], json!(500.0), "{t}");
    assert_eq!(t["min"][1], json!(-255.0), "{t}");
    assert_eq!(t["max"][2], json!(-147.0), "{t}");
}

#[test]
fn the_machine_table_readout_does_not_state_a_travel_below_the_file() {
    let mut c = Client::new();
    let m = c.ok("load_machine", json!({ "builtin": PICOMAX }));
    assert_table(&m["table"]);
    let f = c.ok("get_fixture_findings", json!({}));
    assert_table(&f["workholding"][0]["table"]);
}

#[test]
fn list_features_says_that_faces_are_mesh_planes_and_counts_the_facets() {
    let mut tris = Vec::new();
    plate(&circle((0.0, 0.0), 10.0, 24), None, 0.0, 10.0, &mut tris);
    let mut s = String::from("solid cyl\n");
    for t in &tris {
        s.push_str(" facet normal 0 0 0\n  outer loop\n");
        for p in [t.a, t.b, t.c] {
            s.push_str(&format!("   vertex {} {} {}\n", p.x, p.y, p.z));
        }
        s.push_str("  endloop\n endfacet\n");
    }
    s.push_str("endsolid cyl\n");
    let path = tmp_dir("table-readouts").join("cyl.stl");
    std::fs::write(&path, s).expect("write stl");
    let mut c = Client::new();
    let out = c.ok("import_model", json!({ "path": path.display().to_string(), "name": "cyl" }));
    assert_eq!(out["model"], json!("cyl"), "{out}");
    let f = c.ok("list_features", json!({ "model": "cyl", "kinds": ["faces", "patches"] }));
    assert_eq!(f["facets_total"], json!(tris.len()), "{f}");
    assert!(f["faces_basis"].as_str().is_some_and(|b| b.starts_with("mesh planes")), "{f}");
    // The curved wall is one mesh plane for each facet: more than the smooth faces.
    assert!(f["faces_total"].as_u64() > f["patches_total"].as_u64(), "{f}");
}
