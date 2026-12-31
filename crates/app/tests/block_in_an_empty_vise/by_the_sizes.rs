//! #9966, the decision of 2026-12-30 for the last push: the hold by the old sizes of an imported
//! block goes away only in a setup with one vise, where the vise and each soft jaw have the shape
//! of their sizes and each fixture has a shape that can be read. In each other setup nothing
//! changes: the findings are those of the sizes, word for word, as before a shape was imported.
//! The hold can be on a right job there (#10234).
//! Provenance: our own fixtures over plain vise practice; the jobs are those of the reviews of
//! #9983.

use super::imported_and_elsewhere::{fixture, soft, solid};
use super::imported_shapes::{one_vise, other_vise, stop_shape};
use super::*;

use camcraft_app::geometry::Triangle;
use camcraft_app::modvise;
use camcraft_app::schema::Facets;
use flecs_ecs::prelude::*;

/// What the seat check says of the setup, word for word.
pub(super) fn said(j: &Job) -> String {
    format!("{:#?}", seat_check::findings(&j.world))
}

/// The shape `far` comes over the block `name`. The findings stay as they were, with a hold of the
/// block, and there is no program.
pub(super) fn as_before(j: &mut Job, name: &str, far: Vec<Triangle>, before: &str, case: &str) {
    j.import_over(name, far);
    assert_eq!(said(j), before, "{case}");
    let holds = j.holds();
    assert!(holds.iter().any(|f| f.what.contains(&format!("the block '{name}' stands "))), "{case}: {holds:?}");
    let why = j.hole(AWAY.0, AWAY.1).expect_err(case);
    assert!(holds.iter().any(|f| why.contains(&f.what)), "{case}: {why}");
}

fn lose_the_shape(j: &Job, name: &str) {
    let (_, e) = camcraft_app::model::named_entities(&j.world).into_iter().find(|(n, _)| n == name).expect("the fixture");
    e.entity_view(&j.world).remove(Facets::id());
}

/// One thing more in the setup, clear of all, and the hold stays. With none of them it goes away. The
/// soft jaw is drawn against its jaw, so only its shape is not known.
#[test]
fn one_thing_that_is_not_known_keeps_the_hold_of_the_sizes() {
    let mod_jaw = |j: &mut Job| {
        let jaw = modvise::preset("1 in grid 3/8-16").expect("preset").fixed();
        fixture(j, "jaw", jaw.mesh().expect("jaw"), spot(700.0, 300.0, 0.0, 0.0), Some(jaw));
    };
    for what in ["nothing", "a second vise", "an imported vise", "an imported soft jaw", "a mod vise jaw", "no shape", "a corrupt shape"] {
        let mut j = one_vise(false);
        let vise = j.empty.clone();
        let name = stop(&mut j, 1.0, 11.0, 0.0);
        let jaw = (what == "an imported soft jaw").then(|| j.insert(&soft(60.0), spot(155.0, 2.0, 0.0, 0.0)));
        match what {
            "a second vise" => drop(j.vise(&sized(CENTRED, 44.0), spot(700.0, 300.0, 0.0, 0.0))),
            "a mod vise jaw" => mod_jaw(&mut j),
            _ => {}
        }
        let plain = |j: &mut Job, shape| fixture(j, "steel", shape, Location::default(), None);
        let mut far = solid([690.0, 290.0, 0.0], [710.0, 310.0, 20.0]);
        let mut before = said(&j);
        match what {
            "an imported vise" => j.import_over(&vise, other_vise()),
            "an imported soft jaw" => j.import_over(jaw.as_deref().expect("jaw"), solid([-30.0, 1.0, 0.0], [30.0, 20.0, 20.0])),
            "no shape" => {
                let other = plain(&mut j, far);
                lose_the_shape(&j, &other);
                before = said(&j);
            }
            "a corrupt shape" => {
                far.push(Triangle { a: Point3::new(-1e160, -1e160, -1e160), ..far[0] });
                plain(&mut j, far);
                before = said(&j);
            }
            _ => {}
        }
        if what == "nothing" {
            j.import_over(&name, stop_shape(-10.0, -1.0));
            j.silent(what);
            j.posts(AWAY, what);
        } else {
            as_before(&mut j, &name, stop_shape(-10.0, -1.0), &before, what);
        }
    }
}

/// Without a hold by the sizes there is no new hold and no new word in such a setup, also where
/// the real shape of the block is 5 mm in the jaw.
#[test]
fn where_the_sizes_hold_nothing_a_second_vise_changes_no_word() {
    for second in [false, true] {
        let mut j = one_vise(false);
        let name = stop(&mut j, 1.0, 0.0, 0.0);
        if second {
            j.vise(&sized(CENTRED, 44.0), spot(700.0, 300.0, 0.0, 0.0));
        }
        let before = said(&j);
        j.import_over(&name, stop_shape(-10.0, 15.0));
        if second { assert_eq!(said(&j), before) } else { j.said(&name, &name, "one vise") }
        j.posts(AWAY, "no hold");
    }
}

/// The vise with the stock, and the empty vise A of the review with its jaw faces at Y42 and Y-42
/// from its own middle, 700 mm away.
fn vise_a() -> (Job, impl Fn(f64, f64, f64) -> Location) {
    let on = |x: f64, y: f64, deg: f64| spot(700.0 + x, 40.0 + y, 0.0, deg);
    let mut j = Job::new([60.0, 44.0, 15.0], spot(0.0, 0.0, 8.0, 0.0));
    j.vise(&sized(CENTRED, 44.0), Location::default());
    j.block([40.0, 40.0, 8.0], Location::default());
    j.empty = j.vise(&sized(CENTRED, 84.0), on(0.0, 0.0, 0.0));
    (j, on)
}

/// The soft jaw stands against the jaw of A and 3.28 mm in the jaw of a second vise that is 6
/// degrees out of square. The two controls are right jobs, and they are held too.
#[test]
fn a_second_vise_out_of_square_keeps_the_hold_of_the_sizes() {
    for (y, deg) in [(-28.0, -6.0), (-33.0, -6.0), (-28.0, 0.0)] {
        let (mut j, on) = vise_a();
        j.insert(&soft(250.0), on(0.0, 30.0, 0.0));
        j.vise(&sized(CENTRED, 44.0), on(150.0, y, deg));
        let name = j.block([20.0, 20.0, 20.0], on(-53.0, 43.0, 0.0));
        let before = said(&j);
        as_before(&mut j, &name, solid([-10.0, 590.0, 0.0], [10.0, 610.0, 20.0]), &before, &format!("Y{y}, {deg} degrees"));
    }
}

/// All is square, and the imported soft jaw has a tab in front of its bar. The bar stands 2 mm in
/// the jaw of the second vise, or 1 mm clear of it: held too.
#[test]
fn an_imported_soft_jaw_with_a_tab_keeps_the_hold_of_the_sizes() {
    for x in [145.5, 148.5] {
        let (mut j, on) = vise_a();
        let jaw = j.insert(&soft(170.0), on(0.0, 27.0, 0.0));
        j.vise(&sized(CENTRED, 84.0), on(x, -41.0, 0.0));
        let name = j.block([20.0, 20.0, 20.0], on(-53.0, 43.0, 0.0));
        let before = said(&j);
        let mut shape = solid([-85.0, 0.0, 0.0], [85.0, 20.0, 20.0]);
        shape.extend(solid([-85.0, -17.0, 0.0], [-75.0, 0.0, 20.0]));
        j.import_over(&jaw, shape);
        as_before(&mut j, &name, solid([-10.0, 590.0, 0.0], [10.0, 610.0, 20.0]), &before, &format!("the second vise at X{x}"));
    }
}

/// The two vises of [`two_vises`], the empty one 84 open, and a soft jaw drawn 5 mm in its jaw with
/// a block that the sizes hold there. `second` adds a third vise.
fn between_vises(width: f64, case: &str, second: impl Fn(&mut Job)) {
    let mut j = Job::new([130.0, 44.0, 15.0], spot(0.0, 0.0, 8.0, 0.0));
    j.vise(&sized(CENTRED, 44.0), Location::default());
    j.block([40.0, 40.0, 8.0], Location::default());
    j.empty = j.vise(&sized(CENTRED, 84.0), spot(128.5, 0.0, 0.0, 0.0));
    j.insert(&soft(width), spot(128.5, 27.0, 0.0, 0.0));
    let name = j.block([20.0, 20.0, 20.0], spot(75.5, 23.0, 0.0, 0.0));
    second(&mut j);
    let before = said(&j);
    as_before(&mut j, &name, solid([-10.0, 277.0, 0.0], [10.0, 297.0, 20.0]), &before, case);
}

/// An imported vise from Y23 is 4 mm in the soft jaw where that stands. From Y12 it is clear of it,
/// and the job is held too.
#[test]
fn a_second_imported_vise_keeps_the_hold_of_the_sizes() {
    for y in [23.0, 12.0] {
        between_vises(125.0, &format!("the second vise from Y{y}"), |j| {
            let second = j.vise(&sized(CENTRED, 44.0), spot(500.0, 0.0, 0.0, 0.0));
            j.import_over(&second, solid([-381.5, y, 0.0], [-361.5, y + 3.0, 20.0]));
        });
    }
}

/// A soft jaw 170 wide is drawn in the jaws of two vises, and it has no place that is clear of the
/// two. One 125 wide does not reach the second vise, and the job is held too.
#[test]
fn a_soft_jaw_at_two_vises_keeps_the_hold_of_the_sizes() {
    for width in [170.0, 125.0] {
        between_vises(width, &format!("a soft jaw {width} wide"), |j| drop(j.vise(&sized(CENTRED, 84.0), spot(258.5, 74.0, 0.0, 0.0))));
    }
}
