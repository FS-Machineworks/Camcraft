//! #8072: law (f) on a ball 3D Finish that leaves stock judges the part
//! grown by the allowance, on flat ground and on a wall, and still reads
//! the bare part everywhere else. Provenance: our own fixture.

use super::finish::finish_envelope;
use super::types::{Mode, VerifyContext, Warning};
use crate::cl::{Move, MoveKind, Toolpath};
use crate::geometry::{Point3, Triangle};
use crate::tools::ToolGeom;

const BALL: ToolGeom = ToolGeom { radius: 3.0, nose_radius: 0.0, flute_len: 20.0, shank_radius: 3.0, shank_len: 0.0, holder_radius: 15.0, holder_len: 30.0 };

fn quad(a: Point3, b: Point3, c: Point3, d: Point3) -> [Triangle; 2] {
    [Triangle::new(a, b, c), Triangle::new(a, c, d)]
}

/// A floor at z 0 for x < 0 and a wall at x 0 from z 0 to 20, with a top.
fn step() -> Vec<Triangle> {
    let p = Point3::new;
    let mut t = Vec::new();
    t.extend(quad(p(-20.0, -20.0, 0.0), p(0.0, -20.0, 0.0), p(0.0, 20.0, 0.0), p(-20.0, 20.0, 0.0)));
    t.extend(quad(p(0.0, 20.0, 0.0), p(0.0, -20.0, 0.0), p(0.0, -20.0, 20.0), p(0.0, 20.0, 20.0)));
    t.extend(quad(p(0.0, -20.0, 20.0), p(20.0, -20.0, 20.0), p(20.0, 20.0, 20.0), p(0.0, 20.0, 20.0)));
    t
}

/// The gouge law (f) reads for one pass along Y with its tip at (x, z).
fn gouge(x: f64, z: f64, leave: f64) -> f64 {
    let part = step();
    let path = Toolpath::new(vec![Move::new(MoveKind::Feed, Point3::new(x, -10.0, z), Point3::new(x, 10.0, z), Some(500.0))]);
    let cx = VerifyContext { model: Some(&part), tool: &BALL, mode: Mode::Envelope, finish_tol: Some(0.05), gouge_tol: 0.01, z_tol: 1e-6, ball_leave: leave, ..Default::default() };
    let mut w = Vec::new();
    finish_envelope(&path, &cx, 0.01, &mut w);
    for x in &w {
        if let Warning::Envelope { gouge_mm, .. } = x {
            assert!(x.blocks_post(), "a cut into the allowance holds the post");
            return *gouge_mm;
        }
    }
    0.0
}

#[test]
fn a_cut_into_the_allowance_is_held_on_the_floor_and_on_the_wall() {
    // Floor: the tip 0.2 up, 0.5 to leave: 0.3 into the allowance.
    assert!((gouge(-10.0, 0.2, 0.5) - 0.3).abs() < 1e-6, "{}", gouge(-10.0, 0.2, 0.5));
    // Wall: the ball 0.2 off it, its tip far over the floor. A lift in Z
    // alone never opens this gap.
    assert!((gouge(-3.2, 6.0, 0.5) - 0.3).abs() < 1e-6, "{}", gouge(-3.2, 6.0, 0.5));
}

#[test]
fn a_ball_on_the_offset_surface_is_clean_and_no_allowance_reads_the_bare_part() {
    assert_eq!(gouge(-10.0, 0.5, 0.5), 0.0);
    assert_eq!(gouge(-3.5, 6.0, 0.5), 0.0);
    assert_eq!(gouge(-10.0, 0.2, 0.0), 0.0);
    assert_eq!(gouge(-3.2, 6.0, 0.0), 0.0);
    assert!((gouge(-10.0, -0.3, 0.0) - 0.3).abs() < 1e-6, "the bare part is still guarded");
}

#[test]
fn only_a_ball_finish_with_an_allowance_reads_the_grown_part() {
    let part = step();
    let nose = ToolGeom { nose_radius: 0.4, ..BALL };
    let cx = |mode, ball_leave, model: bool, finish_tol| VerifyContext { model: model.then_some(&part[..]), tool: &BALL, mode, finish_tol, ball_leave, ..Default::default() };
    let tol = Some(0.05);
    assert_eq!(super::finish_ball_leave(&cx(Mode::Envelope, 0.5, true, tol)), Some(0.5));
    assert_eq!(super::finish_ball_leave(&cx(Mode::Envelope, 0.0, true, tol)), None);
    assert_eq!(super::finish_ball_leave(&cx(Mode::Rotary, 0.5, true, tol)), None, "the rotary law has its own reader");
    assert_eq!(super::finish_ball_leave(&cx(Mode::Envelope, 0.5, false, tol)), None);
    assert_eq!(super::finish_ball_leave(&cx(Mode::Envelope, 0.5, true, None)), None);
    let turned = VerifyContext { tool: &nose, ..cx(Mode::Envelope, 0.5, true, tol) };
    assert_eq!(super::finish_ball_leave(&turned), None, "a turning nose keeps its own scan");
}
