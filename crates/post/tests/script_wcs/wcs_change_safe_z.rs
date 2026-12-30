//! #10000: Mill posts with no lift to a machine height refuse a change of work
//! offset inside one program, naming `safe_retract` and "One file per setup".
//! Posts that can lift to a stated `safeRetractZ` lift first, select the new
//! offset, move X/Y at the lift height, and only then descend Z.
//!
//! Provenance: our synthetic two-offset stream (G54 then G55, second part at
//! X40 Y10 with clearance Z46); requirements from issue #10000.

use std::path::PathBuf;

use camcraft_post::cl::{MoveKind, PathBuilder};
use camcraft_post::geometry::Point3;
use camcraft_post::post::{Dump, cnc, dump, engine};
use serde_json::{Value, json};

fn read(rel: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

fn machine(safe_z: Option<f64>) -> Value {
    let mut m: Value = serde_json::from_str(&read("assets/machines/3axis-vmc.mch")).expect("machine");
    let obj = m.as_object_mut().expect("object");
    match safe_z {
        Some(z) => {
            obj.insert("safeRetractZ".into(), json!(z));
        }
        None => {
            obj.remove("safeRetractZ");
        }
    }
    m
}

fn two_ops(off1: u32, off2: u32) -> String {
    let mut b1 = PathBuilder::new(Point3::new(0.0, 0.0, 46.0));
    b1.push(MoveKind::Rapid, Point3::new(0.0, 0.0, 46.0), None);
    b1.push(MoveKind::Feed, Point3::new(0.0, 0.0, 15.0), Some(500.0));
    b1.push(MoveKind::Rapid, Point3::new(0.0, 0.0, 46.0), None);
    let p1 = b1.finish();

    let mut b2 = PathBuilder::new(Point3::new(40.0, 10.0, 46.0));
    b2.push(MoveKind::Rapid, Point3::new(40.0, 10.0, 46.0), None);
    b2.push(MoveKind::Feed, Point3::new(40.0, 10.0, 15.0), Some(500.0));
    b2.push(MoveKind::Rapid, Point3::new(40.0, 10.0, 46.0), None);
    let p2 = b2.finish();

    let mut all = Vec::new();
    for (op, off, path) in [("Cut1", off1, &p1), ("Cut2", off2, &p2)] {
        let d = Dump {
            op_name: op, tool_number: 1, tool_name: "EM6", tool_kind: "flat",
            tool_diameter: 6.0, rpm: 4000.0, clearance_z: 46.0, retract_z: 46.0,
            stock_top_z: 20.0, origin: [0.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut r = dump(path, &d);
        r.retain(|v| !matches!(v, cnc::Record::Param { name, .. } if name == "WorkOffset"));
        r.insert(0, cnc::Record::Param { name: "WorkOffset".into(), value: json!(off) });
        all.extend(r);
    }
    cnc::serialize(&all)
}

fn run(stem: &str, m: &Value, off1: u32, off2: u32, options: &Value) -> engine::PostOutput {
    engine::run_with(&read(&format!("assets/posts/{stem}.cps")), m, &two_ops(off1, off2), options)
        .unwrap_or_else(|why| panic!("{stem}: {why}"))
}

fn has_refusal(out: &engine::PostOutput) -> bool {
    out.warnings
        .iter()
        .any(|w| w.contains("safe_retract") && w.contains("One file per setup"))
}

fn cut2_slice(program: &str) -> &str {
    let idx = program.find("Cut2").or_else(|| program.find("CUT2")).unwrap_or(0);
    let start = program[..idx].rfind('\n').map_or(0, |i| i + 1);
    &program[start..]
}

#[test]
fn posts_without_safe_z_refuse_wcs_change_and_name_both_ways_out() {
    let posts: &[(&str, Value)] = &[
        ("linuxcnc", Value::Null),
        ("tormach", Value::Null),
        ("mach3", Value::Null),
        ("grbl", Value::Null),
        ("grblhal", Value::Null),
        ("fluidnc", Value::Null),
        ("tinyg", Value::Null),
        ("sinumerik", Value::Null),
        ("sinumerik-810m", Value::Null),
        ("carvera", Value::Null),
        ("richauto", json!({ "ReadG54": true })),
    ];
    for (stem, opts) in posts {
        let out = run(stem, &machine(None), 1, 2, opts);
        assert!(has_refusal(&out), "{stem}: expected refusal naming safe_retract and One file per setup, got {:?}", out.warnings);
        // Same offset: no WCS-change refusal.
        let same = run(stem, &machine(None), 1, 1, opts);
        assert!(!has_refusal(&same), "{stem}: unexpected refusal on same offset: {:?}", same.warnings);
    }
}

#[test]
fn lifting_posts_with_safe_z_lift_then_move_xy_before_z() {
    let lifting = ["linuxcnc", "tormach", "mach3", "grbl", "grblhal", "fluidnc", "tinyg", "sinumerik"];
    for stem in lifting {
        let out = run(stem, &machine(Some(0.0)), 1, 2, &Value::Null);
        assert!(!has_refusal(&out), "{stem}: unexpected refusal with safeRetractZ: {:?}", out.warnings);
        let code: String = cut2_slice(&out.program)
            .lines()
            .filter(|l| !l.trim_start().starts_with('(') && !l.trim_start().starts_with(';'))
            .collect::<Vec<_>>()
            .join("\n")
            .to_uppercase();
        let lift = code.find("G53").unwrap_or_else(|| panic!("{stem}: missing G53 lift in Cut2\n{code}"));
        let wcs = code.find("G55").unwrap_or_else(|| panic!("{stem}: missing G55 in Cut2\n{code}"));
        let xy = code[wcs..].find("X40").unwrap_or_else(|| panic!("{stem}: missing X40 after G55\n{code}"));
        let desc = code[wcs..].find("Z46").or_else(|| code[wcs..].find("Z15"));
        assert!(lift < wcs, "{stem}: G53 lift must precede G55\n{code}");
        if let Some(z_at) = desc {
            assert!(xy < z_at, "{stem}: X/Y must precede Z descent after G55\n{code}");
        }
    }
}

#[test]
fn sinumerik_810m_without_safe_z_refuses_and_keeps_section_two() {
    let out = run("sinumerik-810m", &machine(None), 1, 2, &Value::Null);
    assert!(has_refusal(&out), "810m: {:?}", out.warnings);
    let tail = cut2_slice(&out.program).to_uppercase();
    assert!(tail.contains("G55"), "810m must not drop section 2 offset\n{tail}");
    assert!(tail.contains("X40") && tail.contains("Y10"), "810m must not drop section 2 moves\n{tail}");
}

#[test]
fn heidenhain_iso_refuses_preset_change_without_machine_lift() {
    let mut m = machine(None);
    let obj = m.as_object_mut().expect("object");
    obj.insert("dialect".into(), json!("itnc530_340422"));
    obj.insert("cycle247".into(), json!("presetTable"));
    let out = run("heidenhain", &m, 1, 2, &Value::Null);
    assert!(has_refusal(&out), "heidenhain: {:?}", out.warnings);
    let same = run("heidenhain", &m, 1, 1, &Value::Null);
    assert!(!has_refusal(&same), "heidenhain same preset: {:?}", same.warnings);
}
