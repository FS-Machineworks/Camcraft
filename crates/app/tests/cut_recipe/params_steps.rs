//! #10006: every `ParamsDto` key with a project file step also steps the cut
//! recipe library version (version 5; `floor_stock` keeps version 2), so
//! older releases refuse the library instead of silently dropping the key.
//! Provenance: issue #10006.

use camcraft_app::cut_recipe::{self, CutRecipe};
use camcraft_app::operation::{OpParams, OpType, seed_params};
use camcraft_app::project;
use serde_json::{Value, json};

fn version_of(text: &str) -> u64 {
    let doc: Value = serde_json::from_str(text).expect("recipe JSON");
    doc["version"].as_u64().expect("version")
}

fn plain(kind: OpType, name: &str) -> CutRecipe {
    CutRecipe {
        name: name.to_owned(),
        tool: "T1".to_owned(),
        material: None,
        params: seed_params(kind.ordinal()),
        spindle_rpm: None,
        open_feeds: Default::default(),
    }
}

fn with_json_patch(kind: OpType, name: &str, patch: impl FnOnce(&mut Value)) -> CutRecipe {
    let mut v = project::params_to_json(&seed_params(kind.ordinal()));
    patch(&mut v);
    let params: OpParams = project::params_from_stored_json(&v).unwrap_or_else(|e| panic!("{name}: {e} for {v}"));
    CutRecipe {
        name: name.to_owned(),
        tool: "T1".to_owned(),
        material: None,
        params,
        spindle_rpm: None,
        open_feeds: Default::default(),
    }
}

fn seven_cases() -> Vec<(&'static str, CutRecipe, CutRecipe)> {
    vec![
        (
            "deep_peck",
            plain(OpType::Drill, "plain_drill"),
            with_json_patch(OpType::Drill, "deep_peck", |v| {
                v["drill"]["deep_peck"] = json!({
                    "decrement": 0.5,
                    "min_peck": 1.0,
                    "chip_break_depth": 0.0,
                    "chip_break_retract": 0.2,
                    "advance_stop": 0.3,
                    "start_depth": 0.0
                });
            }),
        ),
        (
            "picks.tabs",
            plain(OpType::Contour, "plain_contour_tabs"),
            with_json_patch(OpType::Contour, "tab_positions", |v| {
                v["contour"]["picks"] = json!({ "tabs": [[33.0, 10.0], [-33.0, -12.0]] });
            }),
        ),
        (
            "edge",
            plain(OpType::Trace, "plain_trace"),
            with_json_patch(OpType::Trace, "trace_edge", |v| {
                v["trace"]["edge"] = json!({ "radial": 4.0, "depth": 1.0, "side": "right" });
            }),
        ),
        (
            "predrilled_only",
            plain(OpType::Pocket, "plain_pocket_pre"),
            with_json_patch(OpType::Pocket, "predrilled_only", |v| {
                v["pocket"]["links"] = json!({
                    "approach": { "predrilled_only": true }
                });
            }),
        ),
        (
            "retract_feed",
            plain(OpType::Pocket, "plain_pocket_rf"),
            with_json_patch(OpType::Pocket, "retract_feed", |v| {
                v["pocket"]["links"] = json!({
                    "approach": { "retract_feed": 777.0 }
                });
            }),
        ),
        (
            "finish",
            plain(OpType::Contour, "plain_contour_fin"),
            with_json_patch(OpType::Contour, "contour_finish", |v| {
                v["contour"]["finish"] = json!({ "allowance": 0.2, "passes": 1, "spring_passes": 0 });
            }),
        ),
        (
            "finish_feed",
            plain(OpType::Contour, "plain_contour_ff"),
            with_json_patch(OpType::Contour, "contour_finish_feed", |v| {
                v["contour"]["finish_feed"] = json!(700.0);
            }),
        ),
    ]
}

#[test]
fn each_of_the_seven_keys_steps_library_to_version_5_and_roundtrips_byte_identically() {
    for (label, without, with_key) in seven_cases() {
        let plain_text = cut_recipe::to_text(std::slice::from_ref(&without)).expect("write plain");
        assert_eq!(version_of(&plain_text), cut_recipe::VERSION, "{label} absent keeps version 1");
        let plain_back = cut_recipe::parse(&plain_text).expect("parse plain");
        assert_eq!(cut_recipe::to_text(&plain_back).expect("rewrite plain"), plain_text, "{label} plain roundtrip");

        let keyed_text = cut_recipe::to_text(std::slice::from_ref(&with_key)).expect("write keyed");
        assert_eq!(
            version_of(&keyed_text),
            cut_recipe::PARAMS_STEP_VERSION,
            "{label} present must write version {}",
            cut_recipe::PARAMS_STEP_VERSION
        );
        let keyed_back = cut_recipe::parse(&keyed_text).expect("parse keyed");
        assert_eq!(keyed_back, [with_key], "{label} preserves every field");
        assert_eq!(cut_recipe::to_text(&keyed_back).expect("rewrite keyed"), keyed_text, "{label} keyed roundtrip");
    }
}

#[test]
fn highest_version_wins_with_spindle_rpm_and_in_mixed_libraries() {
    for (label, _, mut keyed) in seven_cases() {
        keyed.spindle_rpm = Some(8000.0);
        let text = cut_recipe::to_text(std::slice::from_ref(&keyed)).expect("write keyed + rpm");
        assert_eq!(
            version_of(&text),
            cut_recipe::PARAMS_STEP_VERSION,
            "{label} + spindle_rpm must not downgrade to v3"
        );
        let back = cut_recipe::parse(&text).expect("parse keyed + rpm");
        assert_eq!(back, [keyed]);
    }

    let floor = with_json_patch(OpType::Pocket, "floor", |v| {
        v["pocket"]["floor_stock"] = json!(0.5);
    });
    let mut rpm = plain(OpType::Face, "rpm");
    rpm.spindle_rpm = Some(6000.0);
    let keyed = seven_cases().into_iter().next().expect("case").2;
    let mut mixed = [plain(OpType::Face, "plain"), floor, rpm, keyed];
    for _ in 0..mixed.len() {
        let text = cut_recipe::to_text(&mixed).expect("write mixed");
        assert_eq!(version_of(&text), cut_recipe::PARAMS_STEP_VERSION, "mixed order keeps highest version");
        assert_eq!(cut_recipe::parse(&text).expect("parse mixed"), mixed);
        mixed.rotate_left(1);
    }
}

#[test]
fn version_above_newest_is_refused_naming_supported_versions() {
    let text = cut_recipe::to_text(&[plain(OpType::Face, "f")]).expect("write");
    let mut doc: Value = serde_json::from_str(&text).expect("json");
    doc["version"] = json!(6);
    let err = cut_recipe::parse(&doc.to_string()).expect_err("v6 refused");
    assert_eq!(err, "cut recipe library version Some(6) is not 1, 2, 3, 4 or 5");
}
