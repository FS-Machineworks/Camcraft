//! #9966 with #10009: a shape that is imported over a block at the only vise of a setup. Where the
//! box round the real shape reaches the other steel, a job that the old sizes hold stays held
//! (`imported_and_held`), and in each other job the post says that nothing checked the two. Where
//! the box does not reach it there is no hold and no word. A setup with something else in it is in
//! `by_the_sizes`.
//! Provenance: our own fixtures over plain vise practice.

use super::*;

use camcraft_app::accessory::mesh::cuboid;
use camcraft_app::commands::UpdateModel;
use camcraft_app::geometry::{Mesh, Triangle};
use camcraft_app::project;

/// [`two_vises`] without the first one: the part lies on the block alone.
pub(super) fn one_vise(soft: bool) -> Job {
    let mut j = one_vise_open(if soft { 84.0 } else { 44.0 });
    if soft {
        for (y, deg) in [(22.0, 0.0), (-22.0, 180.0)] {
            j.insert(&Accessory::SoftJaw { width: 125.0, height: 20.0, thickness: 20.0, spec: JawSpec::default() }, spot(128.5, y, 0.0, deg));
        }
    }
    j
}

pub(super) fn one_vise_open(opening: f64) -> Job {
    let mut j = Job::new([130.0, 44.0, 15.0], spot(0.0, 0.0, 8.0, 0.0));
    j.block([40.0, 40.0, 8.0], Location::default());
    j.empty = j.vise(&sized(CENTRED, opening), spot(128.5, 0.0, 0.0, 0.0));
    j
}

/// The stop of [`stop`] from `y0` to `y1` in its own frame, in place of -10 to 10.
pub(super) fn stop_shape(y0: f64, y1: f64) -> Vec<Triangle> {
    cuboid(Point3::new(-10.0, y0, 0.0), Point3::new(10.0, y1, 20.0))
}

/// The mesh of the empty vise of [`one_vise`] with one more piece in it.
pub(super) fn other_vise() -> Vec<Triangle> {
    let mut t = sized(CENTRED, 44.0).mesh().expect("vise");
    t.extend(cuboid(Point3::new(-1.0, -1.0, 1.0), Point3::new(1.0, 1.0, 2.0)));
    t
}

impl Job {
    pub(super) fn import_over(&mut self, name: &str, shape: Vec<Triangle>) {
        let cmd = UpdateModel::new(&self.world, name, Mesh::from_facets(shape)).expect("shape");
        self.h.execute(&self.world, cmd);
    }

    /// No hold. One warning, on `block`, that names the empty vise and the one with the shape.
    pub(super) fn said(&self, block: &str, shape: &str, case: &str) {
        let all = seat_check::findings(&self.world);
        let words = format!("it stands at the vise '{}', and '{shape}' has an imported shape", self.empty);
        let said: Vec<&Finding> = all.iter().filter(|f| f.what.contains("imported shape")).collect();
        assert!(said.len() == 1 && said[0].fixture == block && said[0].level == Level::Unchecked, "{case}: {all:?}");
        assert!(said[0].what.contains(&words), "{case}: {words}: {all:?}");
        assert!(self.holds().is_empty(), "{case}: {all:?}");
    }

    /// No hold, and no word of a shape.
    pub(super) fn silent(&self, case: &str) {
        let all = seat_check::findings(&self.world);
        assert!(!all.iter().any(|f| f.level == Level::Hold || f.what.contains("imported shape")), "{case}: {all:?}");
    }

    /// The hold of the empty vise names `block` 11 mm in a jaw.
    fn held_beside(&self, block: &str, case: &str) {
        let holds = self.holds();
        let words = format!("the block '{block}' stands 11.000 mm in a jaw");
        assert!(holds.len() == 1 && holds[0].fixture == self.empty && holds[0].what.contains(&words), "{case}: {holds:?}");
    }
}

#[test]
fn a_shape_imported_over_the_block_is_said_where_no_size_holds() {
    for soft in [false, true] {
        // By its sizes 11 mm in the jaw, by its shape before it.
        let mut j = one_vise(soft);
        let name = stop(&mut j, 1.0, 11.0, 0.0);
        j.import_over(&name, stop_shape(-10.0, -1.0));
        j.silent("a smaller stop");
        j.posts(AWAY, "a smaller stop");
        // By its sizes against the jaw, by its shape 5 mm in it.
        let mut j = one_vise(soft);
        let name = stop(&mut j, 1.0, 0.0, 0.0);
        j.import_over(&name, stop_shape(-10.0, 15.0));
        j.said(&name, &name, "a larger stop");
        j.posts(AWAY, "a larger stop");
    }
}

/// A tilted vise reads the shape in its own frame, and a block with its own shape beside an
/// imported one is held as before.
#[test]
fn a_tilted_vise_reads_the_shape_and_holds_the_other_block() {
    let at = Location { pos: Point3::new(500.0, 40.0, 10.0), rot: quat_from_axis_angle(0, 20.0_f64.to_radians()) };
    let on = |x: f64, y: f64| Location { pos: transform_point(Point3::new(x, y, 0.0), at.pos, at.rot), rot: at.rot };
    for (y, y0, y1, reaches) in [(23.0, -10.0, -1.0, false), (12.0, -10.0, 15.0, true)] {
        let case = format!("the shape reaches the jaw: {reaches}");
        let mut j = Job::new([60.0, 44.0, 15.0], spot(0.0, 0.0, 8.0, 0.0));
        j.block([40.0, 40.0, 8.0], Location::default());
        j.empty = j.vise(&sized(CENTRED, 44.0), at);
        let name = j.block([20.0, 20.0, 20.0], on(-53.0, y));
        j.import_over(&name, stop_shape(y0, y1));
        if reaches { j.said(&name, &name, &case) } else { j.silent(&case) }
        let other = j.block([20.0, 20.0, 20.0], on(20.0, 23.0));
        j.held_beside(&other, &case);
    }
}

/// A saved file gives the vise, the block and the soft jaws back with the shape of their sizes:
/// none of them counts as imported, and the block is still held.
#[test]
fn a_reopened_file_still_holds_the_block() {
    for soft in [false, true] {
        let mut j = one_vise(soft);
        let name = stop(&mut j, 1.0, 11.0, 0.0);
        let text = project::save_text(&j.world).expect("saved");
        let world = new_world();
        project::open(&world, &text).expect("opened");
        j.world = world;
        j.held(&name, 11.0, if soft { "the soft jaw '" } else { "a jaw" }, &format!("reopened, soft jaws {soft}"));
    }
}
