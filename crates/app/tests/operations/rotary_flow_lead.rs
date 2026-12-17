//! #6762 part 1b: Rotary Flow's tangential lead through the operation
//! layer, on the laid bar's neck band (the rotary suite's fixture) on
//! the microARC's stated A. With the lead on, every pass enters and
//! leaves along a proven half circle: no plunge lands on the finished
//! neck and no lift leaves it along the radial, the kernel's notes
//! count the leads, and the program verifies with nothing that holds
//! the post. The lead edits the generation stamp; off says nothing
//! and stays the program it was (the Flow goldens pin its bytes).
//!
//! Provenance: our own fixture (`common::rotary_bar`) over our own
//! machine file and commands; nothing of vendor binaries.
//!
//! Gate map (M4.4): covers app::operation (the RotaryFlow arm, its
//! stamp), camcraft-motion (rotary_flow, rotary_lead), app::verify.

use flecs_ecs::prelude::World;

use camcraft_app::cl::{Move, MoveKind, Toolpath};
use camcraft_app::commands::{AddTool, CreateOperation, History, ImportModel, LoadMachine, SetStock};
use camcraft_app::geometry::{Mesh, Point3, quat_from_axis_angle};
use camcraft_app::model;
use camcraft_app::multiaxis::RotaryLead;
use camcraft_app::operation::{GenStamp, OpParams};
use camcraft_app::schema::{Location, Operation};
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::verify::Warning;

use crate::common::rotary_bar::{BAR_R, HALF_L, Kind, R, band_picks, laid_at, params};

/// The finished neck's ball-centre radius: the r5 neck plus the ball.
const NECK_C: f64 = 5.0 + R;

fn world_with(lead: RotaryLead) -> World {
    let world = camcraft_app::world::new_world();
    let mut h = History::default();
    let tool = catalog().into_iter().find(|(n, _)| *n == "BN-0600").map(|(_, t)| t).expect("catalog ball");
    h.execute(&world, AddTool::new(&world, "BN-0600", tool).expect("tool"));
    h.execute(&world, LoadMachine::builtin(&world, "Tormach 770MX + microARC 4").expect("machine"));
    let loc = Location { pos: Point3::new(-HALF_L, 0.0, 0.0), rot: quat_from_axis_angle(1, std::f64::consts::FRAC_PI_2) };
    let stock = SetStock::new(&world, StockShape::Cylinder { diameter: 2.0 * BAR_R, height: 2.0 * HALF_L }, loc);
    h.execute(&world, stock.expect("bar stock"));
    h.execute(&world, ImportModel::from_mesh("bar", Mesh::from_facets(laid_at(72))));
    let mut p = params(Kind::Flow);
    if let OpParams::RotaryFlow { pass_lead, .. } = &mut p {
        *pass_lead = lead;
    }
    h.execute(&world, CreateOperation::new(&world, "OP", "BN-0600", band_picks(&world), p).expect("create"));
    world
}

fn generate(world: &World) -> (Toolpath, Vec<Warning>) {
    let e = model::find_by_name(world, "OP").expect("op");
    let op: Operation = model::operation_of(world, &e).expect("operation");
    camcraft_app::operation::generate(world, &op, "OP").unwrap_or_else(|e| panic!("the band generates: {e}"))
}

fn stamp(world: &World) -> Option<GenStamp> {
    let e = model::find_by_name(world, "OP").expect("op");
    let op = model::operation_of(world, &e).expect("operation");
    camcraft_app::operation::current_stamp(world, &op.tool, &op.src, &op.params, "OP", op.setup.as_deref())
}

/// The ball centre of a move about the laid bar's axis (world X): the
/// tip pushed back out along its own pose by the ball radius.
fn centre(m: &Move) -> Point3 {
    let a = m.axis.unwrap_or([0.0, 0.0, 0.0]);
    Point3::new(m.to.x + a[0] * R, m.to.y + a[1] * R, m.to.z + a[2] * R)
}

fn rho(p: Point3) -> f64 {
    p.y.hypot(p.z)
}

#[test]
fn the_lead_on_leaves_no_radial_plunge_or_lift_on_the_neck_and_verifies_clean() {
    let (off, _) = generate(&world_with(RotaryLead::None));
    let on_world = world_with(RotaryLead::Tangential { radius: 0.5 });
    let (on, warns) = generate(&on_world);
    let held: Vec<&Warning> = warns.iter().filter(|w| w.blocks_post()).collect();
    assert!(held.is_empty(), "verify holds the post on the leads: {held:?}");
    let notes = on.notes.join("\n");
    assert!(!notes.contains("keeps its"), "every lead fits on the neck: {notes}");
    let count = |p: &Toolpath| p.moves.iter().filter(|m| m.kind == MoveKind::Plunge).count();
    let written = notes
        .split("tangential leads of 0.500 mm radius - ")
        .nth(1)
        .and_then(|t| t.split(' ').next())
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("the lead count is said: {notes}"));
    assert_eq!(written, count(&off), "one lead-in for every pass the off program plunged onto: {notes}");
    // The off program plunges onto the neck; the lead-on program lands
    // each plunge on its lead circle, 2r out, and feeds the rest.
    assert!(off.moves.iter().any(|m| m.kind == MoveKind::Plunge && rho(centre(m)) < NECK_C + 0.05), "the off fixture plunges onto the neck");
    for (i, m) in on.moves.iter().enumerate().filter(|(_, m)| m.kind == MoveKind::Plunge) {
        assert!(rho(centre(m)) > NECK_C + 0.9, "move {i}: a plunge lands on the finished neck at R {:.3}", rho(centre(m)));
    }
    // No move leaves the neck along the radial: a lead-out's first
    // chord runs along the pass, not out of it.
    for (i, w) in on.moves.windows(2).enumerate() {
        let (a, b) = (centre(&w[0]), centre(&w[1]));
        let d = b - a;
        let len = d.dot(d).sqrt();
        if rho(a) < NECK_C + 0.05 && len > 1e-6 && rho(b) > rho(a) {
            let out = (rho(b) - rho(a)) / len;
            assert!(out < 0.9, "move {}: a radial lift off the finished neck ({out:.3} of the move is radial)", i + 1);
        }
    }
    assert!(on.moves.len() > off.moves.len(), "the leads add their chords");
    assert!(!off.notes.iter().any(|n| n.contains("tangential lead")), "the lead off says nothing");
}

#[test]
fn the_lead_edits_the_stamp_and_off_adds_nothing() {
    let (off, on) = (stamp(&world_with(RotaryLead::None)), stamp(&world_with(RotaryLead::Tangential { radius: 0.5 })));
    assert!(off.is_some() && on.is_some(), "both ops stamp");
    assert_ne!(off, on, "a lead edit regenerates");
    assert_ne!(stamp(&world_with(RotaryLead::Tangential { radius: 0.75 })), on, "the radius is in the stamp");
}
