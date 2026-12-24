//! #8605: which tagged body is the part in a stock.
//! Provenance: rows of the reviews of #8726.
use super::*;

/// Small bodies with no tag, away from the stock, do not hide that the tagged
/// part stands in it.
#[test]
fn bodies_beside_the_stock_do_not_hide_the_part_in_it() {
    for others in [1, 2] {
        let (world, mut h) = on_the_stock(false);
        (0..others).for_each(|k| body_beside(&world, &mut h, k));
        h.execute(&world, TagFixture::new(&world, "part", Some("Setup1")).expect("tag"));
        h.execute(&world, TurnFixture::new(&world, "part", 2, -90.0).expect("turn"));
        assert!(notes(&world, "Cut").contains(&REPICK.to_owned()), "others={others}: {:?}", notes(&world, "Cut"));
    }
}

/// An imported vise that sinks into the block is not the part: its move takes
/// no place of an operation on the stock with it, and the user is asked.
#[test]
fn a_vise_that_sinks_into_the_stock_is_not_the_part() {
    for part_beside in [false, true] {
        the_vise_leaves_the_slot(part_beside);
    }
}

fn the_vise_leaves_the_slot(part_beside: bool) {
    let (p, tool) = a_slot();
    let (world, mut h) = document(Case::Baked, tool);
    let vise = camcraft_app::geometry::cube(Point3::new(-10.0, CELL - 1.0, -HALF_T), Point3::new(10.0, CELL + 30.0, HALF_T));
    h.execute(&world, ImportModel::from_mesh("vise", vise));
    let at = |x: f64| Location { pos: Point3::new(x, 0.0, 0.0), ..Default::default() };
    if part_beside {
        h.execute(&world, MoveModel::new(&world, "part", at(500.0)).expect("the part is not in this stock"));
    } else {
        h.execute(&world, camcraft_app::commands::DeleteEntity::new(&world, "part").expect("no part in the document"));
    }
    h.execute(&world, CreateOperation::new(&world, "Cut", tool, SrcRef::Stock, p).expect("create"));
    h.execute(&world, TagFixture::new(&world, "vise", Some("Setup1")).expect("tag"));
    let slot = || model::operation_of(&world, &model::find_by_name(&world, "Cut").unwrap()).unwrap();
    let before = slot();
    h.execute(&world, MoveFixture::new(&world, "vise", at(5.0)).expect("move the vise"));
    assert!(slot() == before, "part_beside={part_beside}: the slot stays where it is");
    assert_eq!(notes(&world, "Cut"), [LOOSE], "part_beside={part_beside}");
}
