//! #4885: the refusals of the V2 Face that read the settings and the tool.
//! The toolpath laws are in `tests/kernel_laws/face_v2.rs` and the app
//! (`view_prefs/planner_compare_face.rs`).

use super::*;

fn params() -> FaceParams {
    FaceParams {
        tool_diameter: 8.0,
        edge_over: [0.0; 2],
        stepover: 4.0,
        clearance_z: 10.0,
        cut_z: -1.0,
        top_z: None,
        stepdown: None,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: true,
        blend_turns: false,
        blend_radius: None,
        holes: FaceHoles::Lift,
        stock_top: Some(0.0),
    }
}

fn job() -> FaceV2Job {
    FaceV2Job { stock: [0.0, 0.0, 80.0, 50.0], flat_width: 8.0, lead_height: None }
}

fn refusal(p: &FaceParams, j: &FaceV2Job) -> String {
    let why = face_v2(p, j).expect_err("V2 refuses").to_string();
    assert!(why.starts_with(V2_FACE) || why.contains(V2_FACE), "{why}");
    assert!(why.contains("turn DEBUGGING V2 PATHS off for the old planner") || why.contains("Face:"), "{why}");
    why
}

#[test]
fn the_recorded_job_is_planned_with_a_note_free_zigzag() {
    let path = face_v2(&params(), &job()).expect("plans");
    assert!(path.moves.len() > 26 && path.notes.is_empty(), "{:?}", path.notes);
}

#[test]
fn each_setting_that_v2_does_not_plan_is_refused_by_name() {
    assert!(refusal(&FaceParams { blend_turns: true, ..params() }, &job()).contains("Arc turns at row ends"));
    assert!(refusal(&FaceParams { holes: FaceHoles::CutAir, ..params() }, &job()).contains("Holes to Lift over"));
    assert!(refusal(&FaceParams { holes: FaceHoles::Through, ..params() }, &job()).contains("Holes to Lift over"));
    assert!(refusal(&FaceParams { stock_top: None, ..params() }, &job()).contains("remaining stock top"));
    assert!(refusal(&FaceParams { edge_over: [1.0, 0.0], ..params() }, &job()).contains("overhang"));
}

#[test]
fn the_step_is_held_to_the_flat_and_a_lead_edge_to_its_height() {
    let wide = FaceV2Job { flat_width: 48.4, ..job() };
    let big = FaceParams { tool_diameter: 60.0, stepover: 55.0, ..params() };
    let why = refusal(&big, &wide);
    assert!(why.contains("55.000") && why.contains("48.400"), "{why}");
    let deep = FaceV2Job { lead_height: Some(0.5), ..job() };
    assert!(refusal(&params(), &deep).contains("lead edge"));
    assert!(refusal(&params(), &FaceV2Job { stock: [0.0, 5.0, 80.0, 5.0], ..job() }).contains("no width"));
}
