//! #6898 replay and serialization pins for `camcraft_app::request::Request`.
//! Provenance: our own round-trip and document-equivalence tests.

use super::{LengthUnit, Request};
use crate::commands::{AddTool, ImportModel};
use crate::geometry::{Point3, cube};
use crate::session::Session;
use crate::tools::catalog;

const IDENTITY_Q: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

fn seeded_session() -> Session {
    let mut s = Session::new();
    let mesh = cube(Point3::new(0.0, 0.0, 0.0), Point3::new(40.0, 30.0, 12.0));
    s.execute(ImportModel::from_mesh("part", mesh));
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-1000-4FL").map(|(_, t)| t).expect("catalog");
    let cmd = AddTool::new(s.world(), "EM-1000-4FL", tool).expect("tool");
    s.execute(cmd);
    s
}

fn save_text(s: &Session, tag: &str) -> String {
    let path = std::env::temp_dir().join(format!("camcraft-6898-{tag}-{}.camproj", std::process::id()));
    let _ = std::fs::remove_file(&path);
    crate::project::save(s.world(), &path).expect("save");
    let text = std::fs::read_to_string(&path).expect("read");
    let _ = std::fs::remove_file(&path);
    text
}

#[test]
fn request_log_round_trips_json_and_replays_to_identical_document() {
    let requests = vec![
        Request::SetUnits { unit: LengthUnit::Inches },
        Request::SetStockBox { dx: 50.0, dy: 40.0, dz: 15.0, pos: [20.0, 15.0, 0.0], rot: IDENTITY_Q },
        Request::SetWcs { pos: [0.0, 0.0, 15.0], rot: IDENTITY_Q },
        Request::SetWcsFlip { flip: [false, true, false] },
        Request::SetToolNumber { name: "EM-1000-4FL".into(), number: Some(7) },
        Request::DuplicateModel { source: "part".into(), new_name: Some("part_copy".into()) },
        Request::DeleteEntity { name: "part_copy".into() },
        Request::Undo,
        Request::Redo,
        Request::RenameTool { from: "EM-1000-4FL".into(), to: "T7-EndMill".into() },
    ];

    let json = serde_json::to_string(&requests).expect("serialize request log");
    let decoded: Vec<Request> = serde_json::from_str(&json).expect("deserialize request log");
    assert_eq!(decoded, requests);
    assert_eq!(decoded[0].name(), "set_units");
    assert_eq!(decoded[9].name(), "rename_tool");

    let mut first = seeded_session();
    let rev1_before = first.revision();
    let r1 = first.replay(&requests).expect("replay first");
    let mut second = seeded_session();
    let rev2_before = second.revision();
    let r2 = second.replay(&decoded).expect("replay decoded");
    assert_eq!(r1, r2);
    assert_eq!(r1, vec![true; requests.len()]);
    assert_ne!(first.revision(), rev1_before);
    assert_ne!(second.revision(), rev2_before);
    assert_eq!(save_text(&first, "first"), save_text(&second, "second"));
}

#[test]
fn invalid_request_refuses_without_moving_revision() {
    let mut s = seeded_session();
    let rev = s.revision();
    let bad = Request::SetStockMaterial { material: Some("unobtanium".into()) };
    let err = s.apply(&bad).expect_err("unknown material must refuse");
    assert!(err.contains("unobtanium"), "{err}");
    assert_eq!(s.revision(), rev);
}
