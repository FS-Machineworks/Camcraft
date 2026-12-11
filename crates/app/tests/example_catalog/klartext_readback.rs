// #2227: every milling catalog case, put on the qualified Picomax with the Heidenhain Klartext
// post, posts or is refused by name; a posted program reads back whole as Klartext and matches
// the plan of its operations (plan-match and coverage pass).
// Provenance: CamCraft's own catalog cases and read-back (camcraft_gcode::readback).
use camcraft_app::commands::{ChangeTool, CreateSetup, GenerateOperation, History, SetSetupMachine, SetSetupPost};
use camcraft_app::schema::PostRef;
use camcraft_app::{model, project, setup, world};

#[path = "../klartext_builtin/readback.rs"]
mod readback;
use super::support::{run_case, CatalogCase};

const POST: &str = "Heidenhain Klartext";
const MILL: &str = "Fehlmann Picomax 55 (iTNC 530)";
/// The spindle's top speed in the Picomax machine file (`spindle.max_speed`). A catalog tool set
/// faster is set to it, as the post's limit refusal asks.
const MAX_RPM: f64 = 9000.0;

/// The cases the Klartext post refuses on the Picomax, and a part of the refusal text. A refusal
/// is visible and by name; a case that posts must not be listed.
const REFUSED: &[(&str, &str)] = &[("probing/probe-face", "unsupported tool kind touch probe")];

fn reads_back_as_klartext(case: &CatalogCase) {
    let label = format!("{}/{}", case.family, case.name);
    let proj = case.dir.join(format!("{}.camproj", case.name));
    let w = world::new_world();
    project::load_noted(&w, &proj).unwrap_or_else(|e| panic!("{label}: load: {e}"));
    let mut history = History::default();
    // A setup-free case posts on its project machine: a setup carries the Picomax for it (an
    // operation without a setup belongs to the first setup).
    if setup::names(&w).is_empty() {
        let cmd = CreateSetup::new(&w, None, None).unwrap_or_else(|e| panic!("{label}: setup: {e}"));
        history.execute(&w, cmd);
    }
    assert!(!setup::names(&w).is_empty(), "{label}: no setup to mount the Picomax on");
    for s in setup::names(&w) {
        let mount = SetSetupMachine::builtin(&w, &s, MILL).unwrap_or_else(|e| panic!("{label}: {s}: {e}"));
        history.execute(&w, mount);
        let post = SetSetupPost::new(&w, &s, Some(PostRef::Named(POST.into())))
            .unwrap_or_else(|e| panic!("{label}: {s}: {e}"));
        history.execute(&w, post);
    }
    for (name, e) in model::named_entities(&w) {
        let Some(mut tool) = model::tool_of(&w, &e).filter(|t| t.rpm > MAX_RPM) else { continue };
        tool.rpm = MAX_RPM;
        let cmd = ChangeTool::new(&w, &name, tool).unwrap_or_else(|e| panic!("{label}: {name}: {e}"));
        history.execute(&w, cmd);
    }
    for (op, _) in setup::operation_order(&w) {
        let cmd = GenerateOperation::new(&w, &op).unwrap_or_else(|e| panic!("{label}: {op}: {e}"));
        history.execute(&w, cmd);
    }
    let listed = REFUSED.iter().find(|(c, _)| *c == label);
    match readback::post_and_read(&w) {
        Err(e) => panic!("{label}: {e}"),
        Ok(Err(refusal)) => {
            println!("{label}: refused: {refusal}");
            assert!(
                listed.is_some_and(|(_, why)| refusal.contains(why)),
                "{label}: the Klartext post refuses: {refusal}"
            );
        }
        Ok(Ok(problems)) => {
            assert!(listed.is_none(), "{label} posts: drop its REFUSED row");
            assert!(problems.is_empty(), "{label}: {problems:#?}");
            println!("{label}: reads back and matches its plan");
        }
    }
}

macro_rules! klartext_case {
    ($test:ident, $family:literal, $name:literal) => {
        #[test]
        fn $test() {
            run_case($family, $name, "reads back as Klartext", reads_back_as_klartext);
        }
    };
}

klartext_case!(contour_tabs_reads_back_as_klartext, "2d", "contour-tabs");
klartext_case!(edge_work_reads_back_as_klartext, "2d", "edge-work");
klartext_case!(first_part_reads_back_as_klartext, "2d", "first-part");
klartext_case!(hole_work_reads_back_as_klartext, "2d", "hole-work");
klartext_case!(slots_reads_back_as_klartext, "2d", "slots");
klartext_case!(rest_reads_back_as_klartext, "3d", "rest");
klartext_case!(rough_finish_reads_back_as_klartext, "3d", "rough-finish");
klartext_case!(probe_face_reads_back_as_klartext, "probing", "probe-face");
