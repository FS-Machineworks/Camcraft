//! #9966, the order of 2026-12-30: the hold by the old sizes of an imported shape goes away only
//! where the box round the real shape meets no other fixture of the setup. A soft jaw is read
//! where it stands on the machine too: against the jaw of the vise, also when it is drawn in it.
//! Provenance: our own fixtures over plain vise practice; the jobs are those of the reviews of
//! #9983.

use super::imported_shapes::{other_vise, stop_shape};
use super::*;

use camcraft_app::accessory::mesh::cuboid;
use camcraft_app::commands::{ImportFixture, ImportModel, InsertFixture};
use camcraft_app::fixture_library::FixtureEntry;
use camcraft_app::geometry::{Mesh, Triangle};
use camcraft_app::modvise;

fn solid(lo: [f64; 3], hi: [f64; 3]) -> Vec<Triangle> {
    cuboid(Point3::new(lo[0], lo[1], lo[2]), Point3::new(hi[0], hi[1], hi[2]))
}

fn soft(width: f64) -> Accessory {
    Accessory::SoftJaw { width, height: 20.0, thickness: 20.0, spec: JawSpec::default() }
}

impl Job {
    /// One hold, on the empty vise, with each of `words`, and no program.
    fn still_held(&mut self, words: &[&str], case: &str) {
        let holds = self.holds();
        assert!(holds.len() == 1 && holds[0].fixture == self.empty && !holds[0].seats(), "{case}: {holds:?}");
        for w in words {
            assert!(holds[0].what.contains(w), "{case}: {w}: {holds:?}");
        }
        let why = self.hole(AWAY.0, AWAY.1).expect_err(case);
        assert!(why.contains(&holds[0].what), "{case}: {why}");
    }

    /// A plain fixture: a mesh with no sizes.
    fn plain(&mut self, lo: [f64; 3], hi: [f64; 3]) -> String {
        let model = ImportModel::from_mesh("steel", Mesh::from_facets(solid(lo, hi)));
        let cmd = ImportFixture::new(&self.world, model, self.setup).expect("a plain fixture");
        let name = cmd.name().to_owned();
        self.h.execute(&self.world, cmd);
        name
    }

    /// The fixed jaw of a mod vise with the middle of its face at `x`, `y`.
    fn mod_jaw(&mut self, x: f64, y: f64) -> String {
        let jaw = modvise::preset("1 in grid 3/8-16").expect("preset").fixed();
        let entry = FixtureEntry {
            name: jaw.base_name(),
            note: None,
            datum: Location::default(),
            facets: jaw.mesh().expect("jaw"),
            step_source: None,
            profile: None,
        };
        let at = spot(x - jaw.centre_x(), y - jaw.face_y(), 0.0, 0.0);
        let cmd = InsertFixture::new(&self.world, &entry, self.setup, at).expect("jaw").with_mod_jaw(jaw);
        let name = cmd.name().to_owned();
        self.h.execute(&self.world, cmd);
        name
    }
}

/// [`two_vises`] with the jaws of the empty vise at Y42 and Y-42, and a soft jaw drawn from Y27
/// to Y47: 5 mm in the jaw. On the machine its face is at Y22.
fn too_deep(width: f64) -> (Job, String) {
    let mut j = Job::new([130.0, 44.0, 15.0], spot(0.0, 0.0, 8.0, 0.0));
    j.vise(&sized(CENTRED, 44.0), Location::default());
    j.block([40.0, 40.0, 8.0], Location::default());
    j.empty = j.vise(&sized(CENTRED, 84.0), spot(128.5, 0.0, 0.0, 0.0));
    let jaw = j.insert(&soft(width), spot(128.5, 27.0, 0.0, 0.0));
    (j, jaw)
}

/// Job 1a: the soft jaw has an imported shape with the same box.
#[test]
fn an_imported_soft_jaw_is_read_where_it_stands() {
    for (y, held) in [(15.0, true), (12.0, false)] {
        let (mut j, jaw) = too_deep(125.0);
        let mut shape = solid([-62.5, 0.0, 0.0], [62.5, 20.0, 20.0]);
        shape.extend(solid([-1.0, 5.0, 5.0], [1.0, 6.0, 6.0]));
        j.import_over(&jaw, shape);
        // Of known sizes, from Y5 to Y25. Held by the old sizes at Y15 only.
        let name = j.block([20.0, 20.0, 20.0], spot(75.5, y, 0.0, 0.0));
        if held {
            let words = format!("the block '{name}' stands 3.000 mm in the soft jaw '{jaw}' ('{jaw}' has an imported shape");
            j.still_held(&[&words, &format!("make the soft jaw '{jaw}' by its sizes in CamCraft")], "1a");
        } else {
            j.silent("against the soft jaw as it stands");
            j.posts(AWAY, "against the soft jaw as it stands");
        }
    }
}

/// Job 1b: the soft jaw has its sizes, and the shape of the block ends at `Y25` or at `Y22`.
#[test]
fn an_imported_block_is_read_against_the_soft_jaw_where_it_stands() {
    for (y1, held) in [(2.0, true), (-1.0, false)] {
        let (mut j, jaw) = too_deep(125.0);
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

/// A soft jaw that is wider than an imported vise: where its jaws are is not known, so the soft
/// jaw can stand each place in front of the one where it is drawn. The block is past the end of
/// the vise.
#[test]
fn a_soft_jaw_in_an_imported_vise_can_stand_nearer() {
    let (mut j, jaw) = too_deep(170.0);
    let vise = j.empty.clone();
    j.import_over(&vise, other_vise(true));
    let name = j.block([20.0, 20.0, 20.0], spot(205.0, 23.0, 0.0, 0.0));
    j.import_over(&name, stop_shape(-10.0, 2.0));
    j.still_held(&[&format!("the block '{name}' stands "), &format!("in the soft jaw '{jaw}'")], "past the end of the vise");
}

/// The block is held for the empty vise by its old sizes. Its real shape is far from that vise,
/// 5 mm in a mod vise jaw or in a plain fixture, or 1 mm clear of it.
#[test]
fn an_imported_block_in_another_fixture_does_not_post() {
    for in_mod_jaw in [true, false] {
        for (deep, held) in [(5.0, true), (-1.0, false)] {
            let case = format!("a mod vise jaw {in_mod_jaw}, {deep} in it");
            let mut j = two_vises(false);
            let name = stop(&mut j, 1.0, 11.0, 0.0);
            // The block is at Y23, and the other steel ends at Y300.
            j.import_over(&name, solid([-10.0, 277.0 - deep, 0.0], [10.0, 297.0 - deep, 20.0]));
            let other = if in_mod_jaw { j.mod_jaw(75.5, 300.0) } else { j.plain([50.0, 270.0, 0.0], [100.0, 300.0, 30.0]) };
            if held {
                let whose = if in_mod_jaw { format!("the mod vise jaw '{other}'") } else { format!("the box round the fixture '{other}'") };
                j.still_held(&[&format!("the block '{name}' stands 5.000 mm in {whose}"), "move the piece"], &case);
                assert_eq!(j.holds()[0].refusal.as_deref(), Some("move the two fixtures apart"), "{case}");
            } else {
                j.posts(AWAY, &case);
            }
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
            let mut j = two_vises(false);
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

/// The imported shape is that of the vise. It ends before the stop, and it is 5 mm in a plain
/// fixture at its other end.
#[test]
fn an_imported_vise_in_another_fixture_does_not_post() {
    for (y, held) in [(-95.0, true), (-101.0, false)] {
        let mut j = two_vises(false);
        stop(&mut j, 1.0, 11.0, 0.0);
        let vise = j.empty.clone();
        j.import_over(&vise, solid([-62.5, -100.0, -30.0], [62.5, 13.0, 30.0]));
        let other = j.plain([118.5, y - 30.0, -10.0], [138.5, y, 10.0]);
        if held {
            let words = format!("the vise '{vise}' stands 5.000 mm in the box round the fixture '{other}' ('{vise}' has an imported shape");
            j.still_held(&[&words, &format!("make the vise '{vise}' by its sizes in CamCraft")], "the vise");
        } else {
            j.posts(AWAY, "the vise is clear");
        }
    }
}

/// An imported plate of 0.035 mm on the seam of the jaw and the bed is half in each of them.
#[test]
fn a_thin_plate_on_the_seam_of_jaw_and_bed_does_not_post() {
    let mut j = two_vises(false);
    let name = stop(&mut j, 1.0, 11.0, 0.0);
    j.import_over(&name, solid([-10.0, 0.0, -0.0175], [10.0, 10.0, 0.0175]));
    j.still_held(&[&format!("the block '{name}' stands 11.000 mm in a jaw")], "on the seam");
}

/// The block and the soft jaw both have imported shapes: the text names the two and each way.
#[test]
fn two_imported_shapes_are_both_named() {
    let (mut j, jaw) = too_deep(125.0);
    j.import_over(&jaw, solid([-62.5, 1.0, 0.0], [62.5, 20.0, 20.0]));
    let name = j.block([20.0, 20.0, 20.0], spot(75.5, 23.0, 0.0, 0.0));
    j.import_over(&name, stop_shape(-10.0, 3.0));
    let ways = format!(
        "('{jaw}' and '{name}' have imported shapes, and the depth is that of the boxes round them: move the piece, or import the shape as it stands clear, or make the soft jaw '{jaw}' by its sizes in CamCraft)"
    );
    j.still_held(&[&format!("the block '{name}' stands 3.000 mm in the soft jaw '{jaw}'"), &ways], "two shapes");
}
