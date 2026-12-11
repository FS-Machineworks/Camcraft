//! Provenance: regression from our SolidCraft plate fixture reported in #3444.
//! Gate map (M12.1): covers camcraft_kernel::machining_mesh.

use camcraft_kernel::machining_mesh::{MeshRefusal, machining_mesh};
use camcraft_kernel::solidcore_impl::SolidcoreKernel;
use camcraft_kernel::solidcore_step::import_step;
use solidcore::kernel::CancelToken;

#[test]
fn hole_on_pocket_wall_meshes_within_tolerance() {
    let bytes = include_bytes!("../../../testdata/models/hole_on_pocket_wall.step");
    let mut kernel = SolidcoreKernel::default();
    let mut imported = import_step(&mut kernel, bytes, &CancelToken::new())
        .expect("the hole on the pocket wall must import");
    assert_eq!(imported.solids.len(), 1, "the plate has one solid");
    let solid = imported.solids.remove(0);
    let mesh = machining_mesh(&solid, 0.005, &CancelToken::new())
        .expect("the hole on the pocket wall must mesh within 0.005 mm");
    assert_eq!(mesh.report.open_sides, 0);
    assert!(mesh.report.deviation.largest() <= 0.005, "{:?}", mesh.report.deviation);
    assert_eq!(mesh.report.faces, 13);
    assert!(mesh.report.volume > 0.0);
    let expected_volume = 140_000.0 - 117.0 * std::f64::consts::PI;
    assert!((mesh.report.volume - expected_volume).abs() < 1.0, "{:?}", mesh.report);
}

#[test]
fn hole_on_pocket_wall_solidcraft_meshes_within_tolerance() {
    let bytes = include_bytes!("../../../testdata/models/hole_on_pocket_wall.sc");
    let imported = camcraft_kernel::solidcraft::import_solidcraft(
        &mut SolidcoreKernel::default(),
        bytes,
        &CancelToken::new(),
    )
    .expect("the hole on the pocket wall must import from Solidcraft");
    let mesh = machining_mesh(&imported.solid, 0.005, &CancelToken::new())
        .expect("the Solidcraft hole on the pocket wall must mesh within 0.005 mm");
    assert_eq!(mesh.report.open_sides, 0);
    assert!(mesh.report.deviation.largest() <= 0.005, "{:?}", mesh.report.deviation);
    assert_eq!(mesh.report.faces, 13);
    assert!(mesh.report.volume > 0.0);
    let expected_volume = 140_000.0 - 117.0 * std::f64::consts::PI;
    assert!((mesh.report.volume - expected_volume).abs() < 1.0, "{:?}", mesh.report);
}

/// The plate at 0.005 mm: the display planner caps a face of it, so the
/// constrained mesher replaces the display plan (#3444).
fn plate() -> camcraft_kernel::solidcore_step::StepSolid {
    let bytes = include_bytes!("../../../testdata/models/hole_on_pocket_wall.step");
    let mut imported = import_step(&mut SolidcoreKernel::default(), bytes, &CancelToken::new())
        .expect("the hole on the pocket wall must import");
    imported.solids.remove(0)
}

/// #3512: a cancel while the constrained mesher runs stops the mesh at
/// once with a refusal that names the fallback; no plan of it is used.
/// The token turns cancelled at its 4th poll: before planning, before the
/// fallback, and once as the wait starts come first, so the cancel falls
/// one wait into the fallback, by the mesh's own work and not by a clock.
#[test]
fn a_cancel_stops_the_constrained_mesher_while_it_runs() {
    let solid = plate();
    let stop = CancelToken::after_polls(4);
    let started = std::time::Instant::now();
    let res = machining_mesh(&solid, 0.005, &stop);
    let took = started.elapsed();
    assert!(
        matches!(res, Err(MeshRefusal::TimedOut("the constrained mesher"))),
        "the cancel must stop the fallback where it runs, got {res:?} after {took:?}"
    );
}

/// #3511: the mesh says which face the constrained mesher replaced the
/// display plan for, and what the display plan had reached there.
#[test]
fn the_mesh_says_which_face_the_constrained_mesher_replaced() {
    let mesh = machining_mesh(&plate(), 0.005, &CancelToken::new()).expect("the plate meshes within 0.005 mm");
    let said: Vec<&String> = mesh.report.notes.iter().filter(|n| n.contains("the constrained mesher replaced the display plan")).collect();
    assert_eq!(said.len(), 1, "one note names the capped face: {:?}", mesh.report.notes);
    assert!(said[0].starts_with("face 12: the display planner capped it at "), "{}", said[0]);
}
