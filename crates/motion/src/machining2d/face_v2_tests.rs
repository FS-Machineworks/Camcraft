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

fn job() -> FaceV2Job<'static> {
    FaceV2Job { stock: [0.0, 0.0, 80.0, 50.0], flat_width: 8.0, lead_height: None, keep_out: &[], steel_reach: 0.0 }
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

#[test]
fn the_box_stock_has_material_inside_its_rectangle_and_nowhere_else() {
    use camcraft_pathkernel::load::StockRead;
    let b = stock::BoxStock::new(V2_FACE, [0.0, 0.0, 80.0, 50.0]).expect("box");
    for (x, y, want) in [(40.0, 25.0, true), (0.0, 0.0, true), (80.0, 50.0, true), (-0.01, 25.0, false), (80.01, 25.0, false), (40.0, -0.01, false), (40.0, 50.01, false)] {
        assert_eq!(b.material_at(Point2::new(x, y)), Some(want), "({x}, {y})");
    }
    assert_eq!(b.boundary().len(), 1, "the outline of the stock is read, so that no sliver is lost");
}

#[test]
fn the_proof_of_cover_names_the_place_that_the_flat_leaves() {
    let rows = [(0.0, -5.0, 85.0), (4.0, 85.0, -5.0), (8.0, -5.0, 85.0)];
    assert_eq!(stock::uncovered(&rows, [0.0, 0.0, 80.0, 8.0], 4.0), None);
    assert!(stock::uncovered(&rows[..2], [0.0, 0.0, 80.0, 12.0], 4.0).is_some_and(|w| w.contains("Y8.000 to Y12.000")));
    assert!(stock::uncovered(&rows, [0.0, 0.0, 80.0, 8.0], 1.5).is_some_and(|w| w.contains("uncut")), "a thinner flat leaves a band");
    assert!(stock::uncovered(&[(4.0, -5.0, 70.0)], [0.0, 0.0, 80.0, 8.0], 4.0).is_some_and(|w| w.contains("stops short")));
}

#[test]
fn steel_in_the_reach_of_the_rows_is_refused_with_its_place() {
    let near = [[81.0, -10.0, 90.0, 60.0]];
    let why = refusal(&params(), &FaceV2Job { keep_out: &near, ..job() });
    assert!(why.contains("no safe air entry beside the stock") && why.contains("X81.000 to X90.000"), "{why}");
    // The first row hangs over the low edge: a jaw along that edge is in reach too.
    let low = [[-10.0, -9.0, 90.0, -0.5]];
    assert!(refusal(&params(), &FaceV2Job { keep_out: &low, ..job() }).contains("safe air entry"));
    // Steel beyond the reach of the disc, and none, plan.
    let far = [[90.0, -10.0, 99.0, 60.0]];
    assert!(face_v2(&params(), &FaceV2Job { keep_out: &far, ..job() }).is_ok());
}

#[test]
fn a_holder_wider_than_the_cutter_widens_the_reach_of_the_steel() {
    // A jaw 12 mm past the row ends: clear of the 4 mm cutter, in reach of a 20 mm holder.
    let jaw = [[104.0, -10.0, 110.0, 60.0]];
    assert!(face_v2(&params(), &FaceV2Job { keep_out: &jaw, ..job() }).is_ok());
    assert!(refusal(&params(), &FaceV2Job { keep_out: &jaw, steel_reach: 20.0, ..job() }).contains("holder reach 20.000"));
}
