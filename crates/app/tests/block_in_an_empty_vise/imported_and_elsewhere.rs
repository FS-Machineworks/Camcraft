//! #9966, the orders of 2026-12-30: with one vise, the hold by the old sizes of an imported block
//! goes away only where the box round the real shape meets no other fixture of the setup, and no
//! two fixtures stand in each other. A soft jaw is read where it stands on the machine too:
//! against the jaw of the vise, also when it is drawn in it.
//! Provenance: our own fixtures over plain vise practice; the jobs are those of the reviews of
//! #9983.

use super::imported_shapes::{one_vise, one_vise_open, stop_shape};
use super::*;

use camcraft_app::accessory::mesh::cuboid;
use camcraft_app::accessory::nest::{Nest, NestShape};
use camcraft_app::commands::InsertFixture;
use camcraft_app::fixture_library::FixtureEntry;
use camcraft_app::geometry::Triangle;
use camcraft_app::modvise::JawParams;

pub(super) fn solid(lo: [f64; 3], hi: [f64; 3]) -> Vec<Triangle> {
    cuboid(Point3::new(lo[0], lo[1], lo[2]), Point3::new(hi[0], hi[1], hi[2]))
}

pub(super) fn soft(width: f64) -> Accessory {
    Accessory::SoftJaw { width, height: 20.0, thickness: 20.0, spec: JawSpec::default() }
}

/// A fixture from the library with the mesh `facets`: a plain one, or a jaw of a mod vise.
pub(super) fn fixture(j: &mut Job, name: &str, facets: Vec<Triangle>, at: Location, jaw: Option<JawParams>) -> String {
    let entry = FixtureEntry { name: name.into(), note: None, datum: Location::default(), facets, step_source: None, profile: None };
    let mut cmd = InsertFixture::new(&j.world, &entry, j.setup, at).expect("fixture");
    if let Some(jaw) = jaw {
        cmd = cmd.with_mod_jaw(jaw);
    }
    let name = cmd.name().to_owned();
    j.h.execute(&j.world, cmd);
    name
}

impl Job {
    /// One hold, on the empty vise, with each of `words`, and no program.
    fn still_held(&mut self, words: &[&str], case: &str) {
        let holds = self.holds();
        assert!(holds.len() == 1 && holds[0].fixture == self.empty && !holds[0].seats(), "{case}: {holds:?}");
        for w in words {
            assert_eq!(holds[0].what.matches(w).count(), 1, "{case}: {w}: {holds:?}");
        }
        let why = self.hole(AWAY.0, AWAY.1).expect_err(case);
        assert!(why.contains(&holds[0].what), "{case}: {why}");
    }

    /// A plain fixture: a mesh with no sizes.
    fn plain(&mut self, lo: [f64; 3], hi: [f64; 3]) -> String {
        fixture(self, "steel", solid(lo, hi), Location::default(), None)
    }

    /// A block that its old sizes hold 11 mm in the soft jaw of [`too_deep`]. Its real shape is far
    /// from each fixture.
    fn old_hold(&mut self) {
        let name = self.block([20.0, 20.0, 20.0], spot(75.5, 23.0, 0.0, 0.0));
        self.import_over(&name, solid([-10.0, 277.0, 0.0], [10.0, 297.0, 20.0]));
    }
}

/// One vise with its jaws at Y42 and Y-42, and a soft jaw drawn from Y27 to Y47: 5 mm in the jaw.
/// On the machine its face is at Y22.
fn too_deep() -> (Job, String) {
    let mut j = one_vise_open(84.0);
    let jaw = j.insert(&soft(125.0), spot(128.5, 27.0, 0.0, 0.0));
    (j, jaw)
}

/// The shape of the block ends at `Y25` or at `Y22`.
#[test]
fn an_imported_block_is_read_against_the_soft_jaw_where_it_stands() {
    for (y1, held) in [(2.0, true), (-1.0, false)] {
        let (mut j, jaw) = too_deep();
        let name = j.block([20.0, 20.0, 20.0], spot(75.5, 23.0, 0.0, 0.0));
        j.import_over(&name, stop_shape(-10.0, y1));
        if held {
            let words = format!("the block '{name}' stands 3.000 mm in the soft jaw '{jaw}' ('{name}' has an imported shape");
            j.still_held(&[&words, "or import the shape as it stands clear"], "1b");
        } else {
            j.silent("against the soft jaw as it stands");
            j.posts(AWAY, "against the soft jaw as it stands");
        }
    }
}

/// The nest of a soft jaw is its own size. The real shape is 1 mm before the wall of a nest that is
/// cut through, where the old sizes are in it; or 3 mm in that wall.
#[test]
fn an_imported_block_is_read_in_the_nest_of_a_soft_jaw() {
    let shape = NestShape::Outline { loops: vec![vec![[-30.0, 0.0], [30.0, 0.0], [30.0, 8.0], [-30.0, 8.0]]] };
    let spec = JawSpec { nest: Some(Nest { shape, depth: 20.0, clearance: 0.0 }), ..JawSpec::default() };
    // The face of the soft jaw is at Y22 and the wall at Y30. The block is at Y23.
    for (y1, held) in [(6.0, false), (10.0, true)] {
        let mut j = one_vise_open(84.0);
        let jaw = j.insert(&Accessory::SoftJaw { width: 125.0, height: 20.0, thickness: 20.0, spec: spec.clone() }, spot(128.5, 22.0, 0.0, 0.0));
        let name = j.block([20.0, 24.0, 20.0], spot(128.5, 23.0, 0.0, 0.0));
        j.import_over(&name, stop_shape(-10.0, y1));
        if held {
            j.still_held(&[&format!("the block '{name}' stands 3.000 mm in the soft jaw '{jaw}'")], "in the wall");
        } else {
            j.posts(AWAY, "in the nest");
        }
    }
}

/// The block is held for the empty vise by its old sizes. Its real shape is far from that vise,
/// 5 mm in a plain fixture, or 1 mm clear of it.
#[test]
fn an_imported_block_in_another_fixture_does_not_post() {
    for (deep, held) in [(5.0, true), (-1.0, false)] {
        let case = format!("{deep} in it");
        let mut j = one_vise(false);
        let name = stop(&mut j, 1.0, 11.0, 0.0);
        // The block is at Y23, and the other steel ends at Y300.
        j.import_over(&name, solid([-10.0, 277.0 - deep, 0.0], [10.0, 297.0 - deep, 20.0]));
        let other = j.plain([50.0, 270.0, 0.0], [100.0, 300.0, 30.0]);
        if held {
            j.still_held(&[&format!("the block '{name}' stands 5.000 mm in the box round the fixture '{other}'"), "move the piece"], &case);
            assert_eq!(j.holds()[0].refusal.as_deref(), Some("move the two fixtures apart"), "{case}");
        } else {
            j.posts(AWAY, &case);
        }
    }
}

/// The real shape is clear of the vise and 7 mm in a second block, or against it. The same with
/// a pair.
#[test]
fn an_imported_piece_in_a_second_block_does_not_post() {
    for pair in [false, true] {
        for (y, held) in [(10.0, true), (3.0, false)] {
            let case = format!("a pair {pair}, the second block at {y}");
            let mut j = one_vise(false);
            let name = if pair {
                let what = Accessory::Parallels { height: 20.0, thickness: 4.0, length: 20.0, spacing: 12.0 };
                j.insert(&what, spot(75.5, 23.0, 0.0, 0.0))
            } else {
                stop(&mut j, 1.0, 11.0, 0.0)
            };
            j.import_over(&name, stop_shape(-10.0, -1.0));
            let other = j.block([20.0, 20.0, 20.0], spot(75.5, y, 0.0, 0.0));
            if held {
                let words = if pair { format!("the parallels '{name}' stand") } else { format!("the block '{name}' stands") };
                j.still_held(&[&format!("{words} 7.000 mm in the block '{other}'")], &case);
            } else {
                j.silent(&case);
                j.posts(AWAY, &case);
            }
        }
    }
}

/// Two imported blocks in each other: the text names the two.
#[test]
fn two_imported_shapes_are_both_named() {
    let mut j = one_vise(false);
    let name = stop(&mut j, 1.0, 11.0, 0.0);
    j.import_over(&name, stop_shape(-10.0, -1.0));
    let other = j.block([20.0, 20.0, 20.0], spot(75.5, 0.0, 0.0, 0.0));
    j.import_over(&other, stop_shape(-10.0, 16.0));
    let ways = "have imported shapes, and the depth is that of the boxes round them: move the piece, or import the shape as it stands clear)";
    j.still_held(&[&format!("the block '{name}' stands 3.000 mm in the block '{other}'"), &format!("('{other}' and '{name}' {ways}")], "two shapes");
}

/// An imported plate of 0.035 mm on the seam of the jaw and the bed is half in each of them.
#[test]
fn a_thin_plate_on_the_seam_of_jaw_and_bed_does_not_post() {
    let mut j = one_vise(false);
    let name = stop(&mut j, 1.0, 11.0, 0.0);
    j.import_over(&name, solid([-10.0, 0.0, -0.0175], [10.0, 10.0, 0.0175]));
    j.still_held(&[&format!("the block '{name}' stands 11.000 mm in a jaw")], "on the seam");
}

/// Two fixtures of the setup in each other cannot be set up. A plain fixture comes from behind into
/// the back of the empty vise. The old sizes of the stop hold the job, so it stays held; with the
/// fixture against the vise, or beside it, it posts. With no old hold there is no new one.
#[test]
fn two_fixtures_in_each_other_keep_the_hold() {
    let back = -22.0 - sized(CENTRED, 44.0).jaw_body_depth;
    for (deep, old_hold, held) in [(5.0, true, true), (0.5, true, true), (0.01, true, false), (0.0, true, false), (-10.0, true, false), (5.0, false, false)] {
        let case = format!("{deep} in the vise, held by the old sizes {old_hold}");
        let mut j = one_vise(false);
        if old_hold {
            let name = stop(&mut j, 1.0, 11.0, 0.0);
            j.import_over(&name, stop_shape(-10.0, -1.0));
        }
        let y = back + deep;
        let other = j.plain([110.0, y - 30.0, 0.0], [147.0, y, 20.0]);
        if held {
            j.still_held(&[&format!("the box round the fixture '{other}' stands {deep:.3} mm in the vise '{}'", j.empty)], &case);
            assert_eq!(j.holds()[0].refusal.as_deref(), Some("move the two fixtures apart"), "{case}");
        } else {
            j.silent(&case);
            j.posts(AWAY, &case);
        }
    }
}

/// A soft jaw that is drawn in the jaw of its vise is no overlap: it stands against that jaw. One
/// that goes 4 mm down into the bed is, and so are two soft jaws in each other, said one time.
#[test]
fn a_soft_jaw_in_other_steel_keeps_the_hold() {
    for (y, z, two, held) in
        [(27.0, 0.0, false, None), (22.0, -4.0, false, Some("4.000 mm in the vise '")), (27.0, 0.0, true, Some("mm in the soft jaw '"))]
    {
        let case = format!("a soft jaw at Y{y}, Z{z}, a second one {two}");
        let mut j = one_vise_open(84.0);
        j.insert(&soft(125.0), spot(128.5, y, z, 0.0));
        if two {
            j.insert(&soft(60.0), spot(140.0, 12.0, 0.0, 0.0));
        }
        j.old_hold();
        match held {
            Some(words) => j.still_held(&[words], &case),
            None => j.posts(AWAY, &case),
        }
    }
}

/// The soft jaw is drawn from Y27, and it stands from Y22, against the jaw of the vise. The other
/// fixture ends at Y26: 1 mm clear of the drawn one and 4 mm in the real one. With its end at Y15
/// it is clear of the two.
#[test]
fn a_soft_jaw_where_it_stands_in_another_fixture_keeps_the_hold() {
    for plain in [true, false] {
        for (end, held) in [(26.0, true), (15.0, false)] {
            let case = format!("a plain fixture {plain}, to Y{end}");
            let (mut j, jaw) = too_deep();
            j.old_hold();
            let other = if plain { j.plain([118.5, end - 3.0, 0.0], [138.5, end, 20.0]) } else { j.insert(&soft(60.0), spot(128.5, end - 20.0, 0.0, 0.0)) };
            if held {
                let whose = if plain { "the box round the fixture" } else { "the soft jaw" };
                j.still_held(&[&format!("the soft jaw '{jaw}' stands 4.000 mm in {whose} '{other}'")], &case);
            } else {
                j.posts(AWAY, &case);
            }
        }
    }
}

/// Behind the moving jaw of a vise with a screw housing, a soft jaw is drawn 4 mm in the back of
/// that jaw and 3 mm in the housing. Against the face of the jaw it is clear of the two, but it is
/// not drawn to stand there. One that ends before the housing is free.
#[test]
fn a_soft_jaw_in_the_screw_housing_keeps_the_hold() {
    let p = sized("6 in", 228.0);
    let (back, housing) = (-p.opening - p.jaw_body_depth, p.jaw_body_depth - p.length + p.housing_length);
    for (deep, held) in [(3.0, true), (-1.0, false)] {
        let mut j = Job::new([60.0, 44.0, 15.0], Location::default());
        j.block([40.0, 40.0, 20.0], spot(0.0, 0.0, -20.0, 0.0));
        j.empty = j.vise(&p, spot(400.0, 0.0, -20.0, 0.0));
        let thickness = back + 4.0 - (housing - deep);
        assert!(thickness > 10.0, "{p:?}");
        let what = Accessory::SoftJaw { width: 60.0, height: 20.0, thickness, spec: JawSpec::default() };
        j.insert(&what, spot(400.0, housing - deep, -20.0, 0.0));
        // 11 mm in the fixed jaw by its old sizes.
        let name = j.block([20.0, 20.0, 20.0], spot(400.0, 1.0, -20.0, 0.0));
        j.import_over(&name, solid([-10.0, 600.0, 0.0], [10.0, 620.0, 20.0]));
        if held {
            let words = format!("3.000 mm in the vise '{}'", j.empty);
            j.still_held(&[&words], "in the housing");
        } else {
            j.posts(AWAY, "before the housing");
        }
    }
}

/// A far point that can be read makes a box over all, so the plain fixture is not clear.
#[test]
fn a_box_over_all_keeps_the_hold() {
    let (mut j, _) = too_deep();
    j.old_hold();
    let mut shape = solid([110.0, 200.0, 0.0], [147.0, 210.0, 20.0]);
    shape.push(Triangle { a: Point3::new(-1e6, -1e6, -1e6), ..shape[0] });
    let name = fixture(&mut j, "steel", shape, Location::default(), None);
    let holds = j.holds();
    assert!(holds.len() == 1 && holds[0].what.contains(&format!("the box round the fixture '{name}'")), "{holds:?}");
}
