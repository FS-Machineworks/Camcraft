//! #5933: the part and solid bounds folded in place equal, bit for bit,
//! the bounds of the copied facets they replaced, for posed models,
//! with a fixture left out of the part.
//! Gate map: app::setup_align (models_aabb_in).
//! Provenance: our own tests over our own setup frame code.

use flecs_ecs::prelude::World;

use super::{alignment, bounds, facets_in, is_part, part_aabb_in, solid_aabb_in};
use crate::commands::{History, ImportModel};
use crate::geometry::{Aabb, Point3, cube};
use crate::model;
use crate::schema::Location;

/// The bounds as computed before #5933: every model's facets copied
/// into one list, then bounded.
fn copied(world: &World, declared: Option<&str>, parts_only: bool) -> Option<Aabb> {
    let tris: Vec<_> = model::model_entities(world)
        .into_iter()
        .filter(|(_, e)| !parts_only || !model::is_fixture(world, e))
        .filter_map(|(_, e)| facets_in(world, &e, declared))
        .flatten()
        .collect();
    bounds(tris.iter().flat_map(|t| [t.a, t.b, t.c]))
}

fn bits(b: Option<Aabb>) -> Option<[u64; 6]> {
    b.map(|b| [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z].map(f64::to_bits))
}

#[test]
fn the_folded_bounds_equal_the_copied_ones() {
    let world = crate::world::new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("a", cube(Point3::new(-3.0, 1.0, 0.5), Point3::new(7.0, 4.0, 9.25))));
    h.execute(&world, ImportModel::from_mesh("b", cube(Point3::ZERO, Point3::new(2.0, 30.0, 1.0))));
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let a = model::find_by_name(&world, "a").expect("a");
    a.entity_view(&world).set(Location { pos: Point3::new(1.5, -2.0, 0.3), rot: [half, 0.0, half, 0.0] });
    let b = model::find_by_name(&world, "b").expect("b");
    b.entity_view(&world).set(Location { pos: Point3::new(-40.0, 0.0, -1.0), rot: [half, 0.0, 0.0, half] });
    assert!(alignment(&world, None).is_none(), "an unaligned document");
    assert!(is_part(&world, &a) && is_part(&world, &b));
    assert!(part_aabb_in(&world, None).is_some());
    assert_eq!(bits(part_aabb_in(&world, None)), bits(copied(&world, None, true)), "the part bounds");
    assert_eq!(bits(super::models_aabb_in(&world, None, super::Kept::Every, |_| true)), bits(copied(&world, None, false)), "every model");
    assert_eq!(bits(solid_aabb_in(&world, None)), bits(model::solid_world_aabb(&world)), "the solid bounds");
}

#[test]
fn an_empty_document_has_no_bounds() {
    let world = crate::world::new_world();
    assert!(part_aabb_in(&world, None).is_none());
    assert!(copied(&world, None, true).is_none());
}

/// The answer is kept for its inputs: asking again walks nothing; a new
/// pose or a new model walks once, and each answer equals the copy's.
#[test]
fn a_kept_answer_is_walked_once_per_input() {
    let world = crate::world::new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("a", cube(Point3::ZERO, Point3::new(5.0, 5.0, 5.0))));
    let _ = part_aabb_in(&world, None);
    let w0 = super::memo::walks();
    for _ in 0..4 {
        assert_eq!(bits(part_aabb_in(&world, None)), bits(copied(&world, None, true)));
    }
    assert_eq!(super::memo::walks(), w0, "asking again walks nothing");
    let a = model::find_by_name(&world, "a").expect("a");
    a.entity_view(&world).set(Location { pos: Point3::new(0.0, 0.0, 12.0), ..Location::default() });
    assert_eq!(bits(part_aabb_in(&world, None)), bits(copied(&world, None, true)), "the moved part");
    let _ = part_aabb_in(&world, None);
    assert_eq!(super::memo::walks(), w0 + 1, "a new pose walks once");
    h.execute(&world, ImportModel::from_mesh("b", cube(Point3::ZERO, Point3::new(1.0, 90.0, 1.0))));
    assert_eq!(bits(part_aabb_in(&world, None)), bits(copied(&world, None, true)), "with a new model");
    let _ = part_aabb_in(&world, None);
    assert_eq!(super::memo::walks(), w0 + 2, "a new model walks once");
}
