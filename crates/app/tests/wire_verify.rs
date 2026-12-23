//! #534 (part of #290 D7): the wire EDM laws at the post gate. A
//! generated Wire Contour is judged in 2.5D against the part and the
//! stock through the whole height the wire passes: a correct die and a
//! correct punch pass and the report names the piece each frees (the
//! die's waste slug, the punch itself); a kerf into the part and a
//! missing start hole block the post by name.
//!
//! Gate map (#534): covers app::posting (posting_wire), app::operation
//! (wire_verify), app::machine::wire_edm, sim::verify::wire.
//! Provenance: our own fixtures. The condition is SYNTHETIC - invented
//! numbers of a plausible size, from no machine's manual (#290 D4,
//! D10); the laws cite their sources in `sim::verify::wire`.

use flecs_ecs::prelude::*;

use camcraft_app::commands::{CreateOperation, GenerateOperation, History, ImportModel, LoadMachine, SetStock};
use camcraft_app::geometry::{Mesh, Point3, Triangle};
use camcraft_app::machine::parse_mch;
use camcraft_app::operation::{Height, OpParams, SrcRef, WireContourOp, WireSide};
use camcraft_app::posting;
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::world::new_world;

const WIRE: &str = include_str!("edm/wire-edm.mch");
const WIRE_ISO: &str = include_str!("edm/wire-iso-fixture.mch");
/// Synthetic: wire 0.25, gap 0.04 - a kerf offset of 0.165.
const TABLE: &str = r#"[{ "id": "C110", "name": "rough", "gap": 0.04, "wire_diameter": 0.25, "role": "rough" }]"#;

/// A 40 x 20 outline with 2 mm corners in 3-degree facets, CCW.
fn outline() -> Vec<(f64, f64)> {
    let (r, hx, hy) = (2.0, 18.0, 8.0);
    let mut pts = Vec::new();
    for (cx, cy, a0) in [(hx, hy, 0.0_f64), (-hx, hy, 90.0), (-hx, -hy, 180.0), (hx, -hy, 270.0)] {
        for s in 0..=30 {
            let t = (a0 + 3.0 * f64::from(s)).to_radians();
            pts.push((cx + r * t.cos(), cy + r * t.sin()));
        }
    }
    pts
}

/// The outline extruded from z = 0 to z = 12.
fn prism(pts: &[(f64, f64)]) -> Mesh {
    let (z0, z1) = (0.0, 12.0);
    let p = |(x, y): (f64, f64), z: f64| Point3::new(x, y, z);
    let mut f = Vec::new();
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        f.push(Triangle::new(Point3::new(0.0, 0.0, z1), p(a, z1), p(b, z1)));
        f.push(Triangle::new(Point3::new(0.0, 0.0, z0), p(b, z0), p(a, z0)));
        f.push(Triangle::new(p(a, z0), p(b, z0), p(b, z1)));
        f.push(Triangle::new(p(a, z0), p(b, z1), p(a, z1)));
    }
    Mesh::from_facets(f)
}

/// A wire EDM document: the synthetic condition, the 40 x 20 prism and
/// a 60 x 60 block of stock `dz` tall around it.
fn doc(dz: f64) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    let mut v: serde_json::Value = serde_json::from_str(WIRE).expect("template json");
    v["edm"]["conditions"] = serde_json::from_str(TABLE).expect("conditions json");
    let m = parse_mch(&v.to_string()).expect("parses");
    h.execute(&world, LoadMachine::new(&world, "wire.mch".into(), Some(m)).expect("mount"));
    h.execute(
        &world,
        camcraft_app::commands::AddTool::new(&world, "EDM-W025", camcraft_app::wire_tools::wire_tool(0.25))
            .expect("wire"),
    );
    h.execute(&world, ImportModel::from_mesh("part", prism(&outline())));
    let stock = SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz }, Location::default()).expect("stock");
    h.execute(&world, stock);
    (world, h)
}

fn cut(world: &World, h: &mut History, name: &str, side: WireSide, start: Option<[f64; 2]>) {
    let op = WireContourOp { lead_arc_radius: None, compensation: Default::default(), top_z: Height::fixed(12.0), bottom_z: Height::fixed(0.0), condition: "C110".into(), side, picks: camcraft_app::path_picks::PathPicks { start: start.map(|[x, y]| camcraft_app::path_picks::PathPick::xy(camcraft_app::geo2d::Point2::new(x, y))).into_iter().collect(), exit: Vec::new(), tabs: Vec::new() }, tabs: None, capture: true, both_pieces_restrained: false, stock_centered_in_xy_travel: false, burnout: None, taper_deg: 0.0, clearance: camcraft_app::operation::DEFAULT_CLEARANCE, four_axis: None, skims: Vec::new(), sharp_corners: false, overlap: 0.0 };
    let c = CreateOperation::new(world, name, "EDM-W025", SrcRef::Entity("part".into()), OpParams::WireContour(op)).expect("op");
    h.execute(world, c);
    if start.is_some() {
        h.execute(world, GenerateOperation::new(world, name).expect("generates"));
    }
}

/// Done means: a clean die and a clean punch pass, and the slug is
/// identified for each - the die frees its waste, the punch frees itself.
#[test]
fn a_correct_die_and_a_correct_punch_pass_and_name_the_piece_they_free() {
    let (world, mut h) = doc(12.0);
    cut(&world, &mut h, "Die1", WireSide::Die, Some([0.0, 0.0]));
    cut(&world, &mut h, "Punch1", WireSide::Punch, Some([-25.0, 0.0]));
    let c = posting::wire_clause(&world);
    assert!(c.problems.is_empty(), "{:?}", c.problems);
    let line = c.line.expect("the judged line");
    assert!(line.starts_with(posting::WIRE_VERDICT), "{line}");
    let (die, punch) = line.split_once("; Punch1").expect("both judged");
    assert!(die.contains("Die1 frees") && die.contains("(waste) into the stated capture"), "the die's slug is waste: {line}");
    assert!(punch.contains("frees") && punch.contains("(the part) into the stated capture"), "the punch drops: {line}");
    // #3215: the 2 mm fillets are cut as arcs read from the facets, judged
    // under the model's chord, and the line says so.
    for cut in [die, punch] {
        assert!(cut.contains("kerf judged under the model's chord tolerance 0.0060 mm"), "{line}");
    }
    let report = posting::verification_report(&world);
    assert!(report.problems.iter().all(|p| !p.contains("wire")), "{:?}", report.problems);
    assert!(report.not_judged.is_some_and(|n| n.contains(posting::WIRE_VERDICT)), "said, not silent");
}

/// Done means: a cut that enters the part blocks the post by name. The
/// die's model is its 12 mm opening, but the plate is 20 mm: above the
/// opening the vertical wire burns the plate itself.
#[test]
fn a_kerf_into_the_part_blocks_the_post_naming_the_move() {
    let (world, mut h) = doc(20.0);
    cut(&world, &mut h, "Die1", WireSide::Die, Some([0.0, 0.0]));
    let problems = posting::verification_gate(&world);
    let gouge = problems.iter().find(|p| p.contains("gouge")).expect("blocked");
    assert!(gouge.starts_with("Die1: wire gouge: the kerf of move 1 enters the part"), "{gouge}");
    assert!(problems.iter().any(|p| p.contains("Die1") && p.contains("not clear for threading")), "{problems:?}");
}

/// Done means: a missing start hole is refused by name at the gate.
#[test]
fn a_missing_start_hole_blocks_the_post() {
    let (world, mut h) = doc(12.0);
    cut(&world, &mut h, "Die1", WireSide::Die, None);
    let problems = posting::verification_gate(&world);
    assert!(problems.iter().any(|p| p.starts_with("Die1: wire no start hole is stated")), "{problems:?}");
}

fn two_punches(gap: f64) -> World {
    let world = new_world();
    let mut h = History::default();
    let m = parse_mch(WIRE_ISO).expect("parses");
    h.execute(&world, LoadMachine::new(&world, "wire-iso.mch".into(), Some(m)).expect("mount"));
    h.execute(
        &world,
        camcraft_app::commands::AddTool::new(&world, "EDM-W025", camcraft_app::wire_tools::wire_tool(0.25))
            .expect("wire"),
    );
    let p1 = camcraft_app::geometry::cube(Point3::new(-20.0, -10.0, 0.0), Point3::new(20.0, 10.0, 12.0));
    let p2 = camcraft_app::geometry::cube(Point3::new(-20.0, 10.0 + gap, 0.0), Point3::new(20.0, 30.0 + gap, 12.0));
    h.execute(&world, ImportModel::from_mesh("punch1", p1));
    h.execute(&world, ImportModel::from_mesh("punch2", p2));
    let at = Location { pos: Point3::new(0.0, 10.0, 0.0), ..Location::default() };
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 120.0, dy: 100.0, dz: 12.0 }, at).expect("stock"));
    let add = |h: &mut History, name: &str, model: &str, tab: [f64; 2], start: [f64; 2]| {
        let tabs = Some(camcraft_app::operation::WireTabs {
            count: Some(1),
            width: Some(2.0),
            at: vec![tab],
            cutoff_condition: "C110".into(),
        });
        let op = WireContourOp {
            lead_arc_radius: None,
            compensation: Default::default(),
            top_z: Height::fixed(12.0),
            bottom_z: Height::fixed(0.0),
            condition: "C110".into(),
            side: WireSide::Punch,
            picks: camcraft_app::path_picks::PathPicks {
                start: vec![camcraft_app::path_picks::PathPick::xy(camcraft_app::geo2d::Point2::new(start[0], start[1]))],
                exit: Vec::new(),
                tabs: Vec::new(),
            },
            tabs,
            capture: false,
            both_pieces_restrained: false,
            stock_centered_in_xy_travel: false,
            burnout: None,
            taper_deg: 0.0,
            clearance: camcraft_app::operation::DEFAULT_CLEARANCE,
            four_axis: None,
            skims: Vec::new(),
            sharp_corners: false,
            overlap: 0.0,
        };
        h.execute(&world, CreateOperation::new(&world, name, "EDM-W025", SrcRef::Entity(model.into()), OpParams::WireContour(op)).expect("op"));
        h.execute(&world, GenerateOperation::new(&world, name).expect("generates"));
    };
    add(&mut h, "Punch1", "punch1", [0.0, -10.0], [-23.0, 0.0]);
    add(&mut h, "Punch2", "punch2", [0.0, 10.0 + gap], [-23.0, 20.0 + gap]);
    world
}

/// #8360: a second tabbed punch whose tab sits in the kerf/opening of
/// an earlier wire cut drops free before its cut-off and must refuse
/// at verify and post (gaps 0.3, 0.5, 0.64 mm); gaps past two kerf
/// widths (0.7 and 5.0 mm) leave a continuous strip to the plate and
/// pass verify and post. An ungenerated or carried-stock unknown plate
/// is also refused by name, never passed as held.
#[test]
fn a_tab_facing_an_earlier_cuts_opening_refuses_when_kerfs_meet() {
    let cps = posting::builtin_post_text("Generic ISO Wire EDM").expect("registered");
    for gap in [0.3, 0.5, 0.64] {
        let world = two_punches(gap);
        let problems = posting::verification_gate(&world);
        assert!(
            problems.iter().any(|p| p.starts_with("Punch2: wire slug:") && p.contains("the tabs do not hold it")),
            "gap {gap}: expected Punch2 TabsDoNotHold refusal, got: {problems:?}"
        );
        let out = std::env::temp_dir().join(format!("camcraft-8360-bad-{}-{}.nc", gap, std::process::id()));
        let err = posting::post_script(&world, &out, cps).expect_err("loose punch 2 must not post");
        let _ = std::fs::remove_file(&out);
        assert!(err.contains("the tabs do not hold it") && !err.contains("states no edm.codes"), "gap {gap}: {err}");
    }

    for gap in [0.7, 5.0] {
        let ok = two_punches(gap);
        let problems = posting::verification_gate(&ok);
        assert!(problems.is_empty(), "gap {gap}: {problems:?}");
        let out = std::env::temp_dir().join(format!("camcraft-8360-ok-{}-{}.nc", gap, std::process::id()));
        let posted = posting::post_script(&ok, &out, cps).expect("control gap posts");
        let _ = std::fs::remove_file(&out);
        assert!(!posted.program.is_empty());
    }

    // Suppressed earlier op does not cut the plate: 0.5 mm Punch2 passes verify.
    let world = two_punches(0.5);
    let p1_e = camcraft_app::model::find_by_name(&world, "Punch1").expect("p1");
    let mut p1_op = camcraft_app::model::operation_of(&world, &p1_e).expect("p1 op");
    p1_op.suppressed = true;
    p1_e.entity_view(&world).set(p1_op);
    assert!(posting::verification_gate(&world).is_empty(), "{:?}", posting::verification_gate(&world));

    // Ungenerated earlier wire op leaves remaining stock unknown: Punch2 refuses by name.
    let mut h2 = History::default();
    let world = new_world();
    let m = parse_mch(WIRE_ISO).expect("parses");
    h2.execute(&world, LoadMachine::new(&world, "wire-iso.mch".into(), Some(m)).expect("mount"));
    h2.execute(
        &world,
        camcraft_app::commands::AddTool::new(&world, "EDM-W025", camcraft_app::wire_tools::wire_tool(0.25))
            .expect("wire"),
    );
    let p1 = camcraft_app::geometry::cube(Point3::new(-20.0, -10.0, 0.0), Point3::new(20.0, 10.0, 12.0));
    let p2 = camcraft_app::geometry::cube(Point3::new(-20.0, 10.5, 0.0), Point3::new(20.0, 30.5, 12.0));
    h2.execute(&world, ImportModel::from_mesh("punch1", p1));
    h2.execute(&world, ImportModel::from_mesh("punch2", p2));
    let at = Location { pos: Point3::new(0.0, 10.0, 0.0), ..Location::default() };
    h2.execute(&world, SetStock::new(&world, StockShape::Box { dx: 120.0, dy: 100.0, dz: 12.0 }, at).expect("stock"));
    let tab_op = |tab: [f64; 2], start: [f64; 2]| OpParams::WireContour(WireContourOp {
        lead_arc_radius: None,
        compensation: Default::default(),
        top_z: Height::fixed(12.0),
        bottom_z: Height::fixed(0.0),
        condition: "C110".into(),
        side: WireSide::Punch,
        picks: camcraft_app::path_picks::PathPicks {
            start: vec![camcraft_app::path_picks::PathPick::xy(camcraft_app::geo2d::Point2::new(start[0], start[1]))],
            exit: Vec::new(),
            tabs: Vec::new(),
        },
        tabs: Some(camcraft_app::operation::WireTabs {
            count: Some(1),
            width: Some(2.0),
            at: vec![tab],
            cutoff_condition: "C110".into(),
        }),
        capture: false,
        both_pieces_restrained: false,
        stock_centered_in_xy_travel: false,
        burnout: None,
        taper_deg: 0.0,
        clearance: camcraft_app::operation::DEFAULT_CLEARANCE,
        four_axis: None,
        skims: Vec::new(),
        sharp_corners: false,
        overlap: 0.0,
    });
    h2.execute(&world, CreateOperation::new(&world, "Punch1", "EDM-W025", SrcRef::Entity("punch1".into()), tab_op([0.0, -10.0], [-23.0, 0.0])).expect("op1"));
    h2.execute(&world, CreateOperation::new(&world, "Punch2", "EDM-W025", SrcRef::Entity("punch2".into()), tab_op([0.0, 10.5], [-23.0, 20.5])).expect("op2"));
    h2.execute(&world, GenerateOperation::new(&world, "Punch2").expect("generates op2"));
    let p2_e = camcraft_app::model::find_by_name(&world, "Punch2").expect("p2");
    let err = camcraft_app::operation::wire_verify::wire_verdict(&world, &p2_e)
        .expect("wire")
        .expect_err("ungenerated earlier wire op leaves stock unknown");
    assert!(err.contains("Punch1") && err.contains("no toolpath"), "{err}");

    // Carried setup stock on a wire EDM is refused by name at verify instead of
    // reading Setup2's own untouched block.
    let mut h_carry = History::default();
    let carry_w = new_world();
    h_carry.execute(&carry_w, LoadMachine::new(&carry_w, "wire-iso.mch".into(), Some(parse_mch(WIRE_ISO).expect("parses"))).expect("mount"));
    h_carry.execute(&carry_w, camcraft_app::commands::AddTool::new(&carry_w, "EDM-W025", camcraft_app::wire_tools::wire_tool(0.25)).expect("wire"));
    h_carry.execute(&carry_w, camcraft_app::commands::CreateSetup::new(&carry_w, Some("Setup1"), None).expect("s1"));
    h_carry.execute(&carry_w, SetStock::new(&carry_w, StockShape::Box { dx: 120.0, dy: 100.0, dz: 12.0 }, at).expect("stock1"));
    h_carry.execute(&carry_w, camcraft_app::commands::CreateSetup::new(&carry_w, Some("Setup2"), Some("Setup1")).expect("s2"));
    h_carry.execute(&carry_w, ImportModel::from_mesh("punch2", camcraft_app::geometry::cube(Point3::new(-20.0, 10.5, 0.0), Point3::new(20.0, 30.5, 12.0))));
    h_carry.execute(&carry_w, CreateOperation::new(&carry_w, "Punch2", "EDM-W025", SrcRef::Entity("punch2".into()), tab_op([0.0, 10.5], [-23.0, 20.5])).expect("op2"));
    h_carry.execute(&carry_w, GenerateOperation::new(&carry_w, "Punch2").expect("generates op2"));
    let s2_e = camcraft_app::model::find_by_name(&carry_w, "Setup2").expect("s2");
    let mut s2_def = camcraft_app::setup::def_of(&carry_w, "Setup2").expect("s2 def");
    s2_def.stock_source = Some(camcraft_app::setup_stock::StockSource::FromPrevious);
    s2_e.entity_view(&carry_w).set(s2_def);
    let p2_c = camcraft_app::model::find_by_name(&carry_w, "Punch2").expect("p2");
    let err = camcraft_app::operation::wire_verify::wire_verdict(&carry_w, &p2_c)
        .expect("wire")
        .expect_err("carried stock must refuse by name");
    assert!(err.contains("Setup1") && err.contains("Setup2"), "{err}");

    // Earlier non-wire op in the same setup refuses by name, never says held.
    let mut h3 = History::default();
    let mill_world = new_world();
    let em = camcraft_app::tools::catalog().remove(0);
    h3.execute(&mill_world, camcraft_app::commands::AddTool::new(&mill_world, em.0, em.1).expect("mill tool"));
    h3.execute(&mill_world, camcraft_app::commands::AddTool::new(&mill_world, "EDM-W025", camcraft_app::wire_tools::wire_tool(0.25)).expect("wire"));
    h3.execute(&mill_world, ImportModel::from_mesh("punch2", camcraft_app::geometry::cube(Point3::new(-20.0, 10.5, 0.0), Point3::new(20.0, 30.5, 12.0))));
    h3.execute(&mill_world, SetStock::new(&mill_world, StockShape::Box { dx: 120.0, dy: 100.0, dz: 12.0 }, at).expect("stock"));
    let face = OpParams::Face {
        floor_stock: 0.0,
        holes: Default::default(),
        tilt: None,
        blend_turns: false,
        blend_radius: None,
        stepover: 3.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(11.5),
        top_z: None,
        stepdown: None,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    };
    h3.execute(&mill_world, CreateOperation::new(&mill_world, "Face1", em.0, SrcRef::Stock, face).expect("face"));
    let m = parse_mch(WIRE_ISO).expect("parses");
    h3.execute(&mill_world, LoadMachine::new(&mill_world, "wire-iso.mch".into(), Some(m)).expect("mount wire"));
    h3.execute(&mill_world, CreateOperation::new(&mill_world, "Punch2", "EDM-W025", SrcRef::Entity("punch2".into()), tab_op([0.0, 10.5], [-23.0, 20.5])).expect("op2"));
    h3.execute(&mill_world, GenerateOperation::new(&mill_world, "Punch2").expect("generates op2"));
    let p2_m = camcraft_app::model::find_by_name(&mill_world, "Punch2").expect("p2");
    let err = camcraft_app::operation::wire_verify::wire_verdict(&mill_world, &p2_m)
        .expect("wire")
        .expect_err("earlier non-wire op must refuse by name");
    assert!(err.contains("Face1") && err.contains("outside the wire laws"), "{err}");
}
