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

/// Setup1 has a stock made from `part` at X30, Setup2 one made from `jaw` at
/// X-30. A Slot on the stock of Setup1; the body in `tagged` is a fixture.
fn two_stocks(tagged: Option<&str>, tilted: bool) -> (World, History) {
    let (p, tool) = a_slot();
    let (world, mut h) = document(Case::Baked, tool);
    let jaw = camcraft_app::geometry::cube(Point3::new(-10.0, -10.0, -5.0), Point3::new(10.0, 10.0, 5.0));
    h.execute(&world, ImportModel::from_mesh("jaw", jaw));
    for (name, x) in [("part", 30.0), ("jaw", -30.0)] {
        let at = Location { pos: Point3::new(x, 0.0, 0.0), ..Default::default() };
        h.execute(&world, MoveModel::new(&world, name, at).expect("move"));
    }
    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup2"));
    for (setup, source) in [("Setup2", "jaw"), ("Setup1", "part")] {
        if camcraft_app::setup::active(&world).as_deref() != Some(setup) {
            h.execute(&world, ActivateSetup::new(&world, Some(setup)).expect("activate"));
        }
        let shape = StockShape::FromModel { source: source.into() };
        h.execute(&world, SetStock::new(&world, shape, Location::default()).expect("a stock made from a body"));
    }
    h.execute(&world, CreateOperation::new(&world, "Cut", tool, SrcRef::Stock, p).expect("create"));
    let mut op = cut(&world);
    let OpParams::Slot { a, .. } = &mut op.params else { panic!("expected Slot") };
    a.x = 30.0;
    if tilted {
        *op.params.tilt_slot().expect("a slot takes a tilt") = Some(Tilt { a_deg: 90.0, b_deg: 0.0, origin: [30.0, 4.0, 5.0], basis_version: 1 });
    }
    set_cut(&world, op);
    if let Some(body) = tagged {
        h.execute(&world, TagFixture::new(&world, body, Some("Setup1")).expect("tag"));
    }
    (world, h)
}

#[test]
fn an_operation_that_goes_to_the_stock_of_an_unknown_part_asks_and_stays() {
    let mut bad = Vec::new();
    for (tagged, tilted) in [("jaw", false), ("jaw", true), ("part", false), ("part", true)] {
        let (world, mut h) = two_stocks(Some(tagged), tilted);
        let before = cut(&world);
        let mut pasted = before.clone();
        let (places, mut said) = (Places::copy(&world, &pasted), Vec::new());
        pasted.setup = Some("Setup2".into());
        places.place(&world, "Cut2", &mut pasted, &mut said).expect("a paste");
        h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("the operation goes there"));
        let after = cut(&world);
        for (way, params, asked) in [("move", &after.params, notes(&world, "Cut")), ("paste", &pasted.params, said)] {
            if *params != before.params || asked != [LOOSE] {
                bad.push(format!("tag on {tagged}, tilted={tilted}, {way}: stays={}, {asked:?}", *params == before.params));
            }
        }
        assert!(h.undo(&world) && cut(&world) == before && notes(&world, "Cut").is_empty(), "undo");
        assert!(h.redo(&world) && cut(&world) == after, "redo");
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// With no tag both parts are known: the places go from one to the other.
#[test]
fn an_operation_that_goes_to_the_stock_of_a_known_part_goes_along() {
    let (world, mut h) = two_stocks(None, false);
    h.execute(&world, SetOperationSetup::new(&world, "Cut", Some("Setup2")).expect("the operation goes there"));
    let OpParams::Slot { a, .. } = cut(&world).params else { panic!("expected Slot") };
    assert!((a.x + 30.0).abs() < 1e-9 && notes(&world, "Cut").is_empty(), "{}", a.x);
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
