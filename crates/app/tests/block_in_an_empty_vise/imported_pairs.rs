//! #9966 with #10057: parallels with an imported shape at the only vise of a setup. The pair is
//! read by the box round it: held where its old sizes hold it and the box reaches the steel.
//! Provenance: our own fixtures over plain vise practice.

use super::imported_shapes::one_vise;
use super::*;

use camcraft_app::accessory::mesh::cuboid;
use camcraft_app::geometry::Triangle;

/// Two bars of 20 x 10 x 20 with 24 between them: 44 over both, as the opening of the vise.
const PAIR: Accessory = Accessory::Parallels { height: 20.0, thickness: 10.0, length: 20.0, spacing: 24.0 };

/// One piece in place of the pair, from `y0` to `y1` in its frame.
fn one_piece(y0: f64, y1: f64) -> Vec<Triangle> {
    cuboid(Point3::new(-10.0, y0, 0.0), Point3::new(10.0, y1, 20.0))
}

/// The pair has another shape: clear of the jaw it has no hold, also where its old sizes are in
/// the jaw, and in a jaw that its old sizes only touch it is said.
#[test]
fn a_shape_imported_over_a_pair_is_read_by_its_box() {
    for soft in [false, true] {
        // By its sizes 11 mm in the jaw, by its shape clear of it.
        let mut j = one_vise(soft);
        let name = j.insert(&PAIR, spot(75.5, 11.0, 0.0, 0.0));
        j.import_over(&name, one_piece(-22.0, 9.0));
        j.silent(&format!("soft jaws {soft}, a smaller piece"));
        // By its sizes against the jaws, by its shape 5 mm in one of them.
        let mut j = one_vise(soft);
        let name = j.insert(&PAIR, spot(75.5, 0.0, 0.0, 0.0));
        j.import_over(&name, one_piece(-22.0, 27.0));
        j.said(&name, &name, &format!("soft jaws {soft}, a larger piece"));
        j.posts(AWAY, "a larger piece");
    }
}
