//! #8605: an operation that goes to a setup whose stock is made from another
//! body asks for a check when a tag hides the part on one side: nothing says
//! then how its places go along. Provenance: a pre-read of #8726.
use super::*;
use camcraft_app::commands::turn_places::Places;
use camcraft_app::commands::{ActivateSetup, CreateSetup, ImportDxf, SetOperationSetup};
use camcraft_app::operation::{FeatureSel, GeoSel, Tilt};
use camcraft_app::schema::Operation;

fn cut(world: &World) -> Operation {
    model::operation_of(world, &model::find_by_name(world, "Cut").unwrap()).unwrap()
}

fn set_cut(world: &World, op: Operation) {
    model::find_by_name(world, "Cut").unwrap().entity_view(world).set(op);
}

/// The part that the stock of a setup names: none (a box with several bodies),
/// or the body that it is made from. `jaw` and `clamp` have a tag: unknown.
/// `BESIDE` is a box around `other` only.
const SEVERAL: &str = "none";
const BESIDE: &str = "none, beside";
const TAGGED: [&str; 2] = ["jaw", "clamp"];
const X: f64 = 30.0;

fn shifted(world: &World, body: &str, by: f64) -> Location {
    let at = model::transform_of(world, &model::find_by_name(world, body).unwrap()).unwrap_or_default();
    Location { pos: Point3::new(at.pos.x + by, at.pos.y, at.pos.z), ..at }
}

fn x_of_body(world: &World, body: &str) -> f64 {
    shifted(world, body, 0.0).pos.x
}

/// Four bodies, two setups, and a Slot on the stock of Setup1 that starts at
/// X30. Setup1 has the stock `old`, Setup2 the stock `new`.
fn pair(old: &str, new: &str, tilted: bool) -> (World, History) {
    let (p, tool) = a_slot();
    let (world, mut h) = document(Case::Baked, tool);
    for (name, x) in [("other", -30.0), ("jaw", -90.0), ("clamp", 90.0)] {
        let cube = camcraft_app::geometry::cube(Point3::new(-10.0, -10.0, -5.0), Point3::new(10.0, 10.0, 5.0));
        h.execute(&world, ImportModel::from_mesh(name, cube));
        h.execute(&world, MoveModel::new(&world, name, shifted(&world, name, x)).expect("move"));
    }
    h.execute(&world, MoveModel::new(&world, "part", shifted(&world, "part", 30.0)).expect("move"));
    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup2"));
    for (setup, body) in [("Setup2", new), ("Setup1", old)] {
        if camcraft_app::setup::active(&world).as_deref() != Some(setup) {
            h.execute(&world, ActivateSetup::new(&world, Some(setup)).expect("activate"));
        }
        let block = |dx, x| (StockShape::Box { dx, dy: 200.0, dz: 40.0 }, Location { pos: Point3::new(x, 0.0, -20.0), ..Default::default() });
        let (shape, at) = match body {
            SEVERAL => block(400.0, 0.0),
            BESIDE => block(40.0, -30.0),
            _ => (StockShape::FromModel { source: body.into() }, Location::default()),
        };
        h.execute(&world, SetStock::new(&world, shape, at).expect("the stock"));
    }
    h.execute(&world, CreateOperation::new(&world, "Cut", tool, SrcRef::Stock, p).expect("create"));
    let mut op = cut(&world);
    let OpParams::Slot { a, .. } = &mut op.params else { panic!("expected Slot") };
    a.x = X;
    if tilted {
        *op.params.tilt_slot().expect("a slot takes a tilt") = Some(Tilt { a_deg: 90.0, b_deg: 0.0, origin: [X, 4.0, 5.0], basis_version: 1 });
    }
    set_cut(&world, op);
    for body in TAGGED {
        h.execute(&world, TagFixture::new(&world, body, Some("Setup1")).expect("tag"));
    }
    assert!(notes(&world, "Cut").is_empty());
    (world, h)
}

/// X of the place that the Slot stores: its start, or its tilted plane.
fn x_of(op: &Operation) -> f64 {
    let mut params = op.params.clone();
    if let Some(Some(tilt)) = params.tilt_slot() {
        return tilt.origin[0];
    }
    let OpParams::Slot { a, .. } = params else { panic!("expected Slot") };
    a.x
}

fn known(body: &str) -> bool {
    body == "part" || body == "other"
}

/// Whether nothing says how a place gets from the one stock to the other. A
/// known part that is in the new box too is still the part.
fn is_open(old: &str, new: &str) -> bool {
    !(old == new || known(old) && (known(new) || new == SEVERAL))
}

/// Each pair of an old and a new part, each body that moves in between, each
/// way. The place is right on the new part, or it stays and the user is asked.
#[test]
fn a_place_goes_from_part_to_part_or_stays_and_asks() {
    let (mut bad, mut rows) = (Vec::new(), 0);
    for (old, new) in [SEVERAL, "part", "jaw"].into_iter().flat_map(|o| [SEVERAL, BESIDE, "part", "other", "jaw", "clamp"].map(|n| (o, n))) {
        for (mover, tilted) in [None, Some("part"), Some("other"), Some("jaw"), Some("clamp")].into_iter().flat_map(|m| [(m, false), (m, true)]) {
            let (world, mut h) = pair(old, new, tilted);
            let mut check = |way: &str, got: f64, asked: &[String], from: f64, moved: bool| {
                let to = if known(new) { x_of_body(&world, new) } else { x_of_body(&world, "part") };
                let place = if known(old) && !TAGGED.contains(&new) { X + to - from } else { X };
                let question = moved || is_open(old, new);
                rows += 1;
                if (got - place).abs() > 1e-9 || asked != vec![LOOSE; usize::from(question)] {
                    bad.push(format!("{old} to {new}, {mover:?} moved, tilted={tilted}, {way}: X{got} for X{place}, {asked:?}, question={question}"));
                }
            };
            let start = if known(old) { x_of_body(&world, old) } else { 0.0 };
            let before = cut(&world);
            let places = Places::copy(&world, &before);
            // The change of the setup is one step: nothing moves in it.
            if mover.is_none() {
                h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("the operation goes there"));
                let (after, asked) = (cut(&world), notes(&world, "Cut"));
                check("setup", x_of(&after), &asked, start, false);
                assert!(h.undo(&world) && cut(&world) == before && notes(&world, "Cut").is_empty(), "{old} to {new}: undo");
                assert!(h.redo(&world) && cut(&world) == after && notes(&world, "Cut") == asked, "{old} to {new}: redo");
            }
            if let Some(body) = mover {
                let to = shifted(&world, body, 8.0);
                if TAGGED.contains(&body) {
                    h.execute(&world, MoveFixture::new(&world, body, to).expect("move the fixture"));
                } else {
                    h.execute(&world, MoveModel::new(&world, body, to).expect("move the part"));
                }
            }
            let (mut pasted, mut said) = (Operation { setup: Some("Setup2".into()), ..before }, Vec::new());
            places.place(&world, "Cut2", &mut pasted, &mut said).expect("a paste");
            let moved = mover.is_some_and(|m| m == old || (old == SEVERAL && known(m)));
            check("paste", x_of(&pasted), &said, start, moved);
        }
    }
    assert_eq!(rows, 18 * 2 * 6);
    assert!(bad.is_empty(), "{} of {rows} rows\n{}", bad.len(), bad.join("\n"));
}

/// The body moves while the operation stays in its setup.
#[test]
fn a_place_goes_with_its_part_or_stays_and_asks() {
    for (old, body, goes, asks) in [
        ("part", "part", true, false), ("part", "jaw", false, false), ("part", "other", false, false),
        ("jaw", "jaw", false, true), ("jaw", "clamp", false, false), ("jaw", "part", false, false),
        (SEVERAL, "jaw", false, false),
    ] {
        let (world, mut h) = pair(old, "part", false);
        let before = cut(&world);
        let to = shifted(&world, body, 8.0);
        if TAGGED.contains(&body) {
            h.execute(&world, MoveFixture::new(&world, body, to).expect("move the fixture"));
        } else {
            h.execute(&world, MoveModel::new(&world, body, to).expect("move the part"));
        }
        let (after, asked) = (cut(&world), notes(&world, "Cut"));
        let place = if goes { X + 8.0 } else { X };
        assert!((x_of(&after) - place).abs() < 1e-9, "{old}, {body} moves: X{} for X{place}", x_of(&after));
        assert_eq!(asked.contains(&LOOSE.to_owned()), asks, "{old}, {body} moves: {asked:?}");
        assert!(h.undo(&world) && cut(&world) == before && notes(&world, "Cut").is_empty(), "{old}, {body}: undo");
        assert!(h.redo(&world) && cut(&world) == after && notes(&world, "Cut") == asked, "{old}, {body}: redo");
    }
}

/// The question holds the post, also when the operation comes from the unknown
/// part.
#[test]
fn the_post_waits_when_the_operation_goes_to_or_from_an_unknown_part() {
    for (old, new) in [("part", "jaw"), ("jaw", "part")] {
        let (world, mut h) = pair(old, new, false);
        h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("the operation goes there"));
        assert!(posts(&world, &mut h).is_err_and(|why| why.contains(LOOSE)), "{old} to {new}");
    }
}

/// Picks on two DXF profiles name no part, and need none: the profiles ride the
/// stock, and so do the places.
#[test]
fn a_paste_of_picks_on_two_profiles_goes_along_with_the_stock() {
    const DXF: &str = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nLWPOLYLINE\n8\ncut\n90\n4\n70\n1\n10\n-15\n20\n-15\n10\n15\n20\n-15\n10\n15\n20\n15\n10\n-15\n20\n15\n0\nENDSEC\n0\nEOF\n";
    for profiles in [vec!["one"], vec!["one", "two"]] {
        let (p, tool) = a_slot();
        let (world, mut h) = document(Case::Baked, tool);
        let shape = StockShape::FromModel { source: "part".into() };
        h.execute(&world, SetStock::new(&world, shape, Location::default()).expect("a stock made from the part"));
        for name in &profiles {
            h.execute(&world, ImportDxf::from_bytes(&world, None, &format!("{name}.dxf"), DXF.as_bytes(), &Default::default()).expect("profile"));
        }
        h.execute(&world, CreateOperation::new(&world, "Cut", tool, SrcRef::Stock, p).expect("create"));
        let layer = |n: &&str| GeoSel { entity: (*n).into(), feature: FeatureSel::SketchLayer("cut".into()) };
        let mut op = Operation { src: SrcRef::Selection(profiles.iter().map(layer).collect()), ..cut(&world) };
        let (places, mut said) = (Places::copy(&world, &op), Vec::new());
        let OpParams::Slot { a: before, .. } = op.params else { panic!("expected Slot") };
        let shift = Location { pos: Point3::new(8.0, 0.0, 0.0), ..Default::default() };
        h.execute(&world, MoveModel::new(&world, "part", shift).expect("move the part"));
        places.place(&world, "Cut2", &mut op, &mut said).expect("a paste");
        let OpParams::Slot { a, .. } = op.params else { panic!("expected Slot") };
        assert!((a.x - before.x - 8.0).abs() < 1e-9 && said == [LOOSE], "{profiles:?}: {} to {}, {said:?}", before.x, a.x);
    }
}
