//! The coarse leg under a rest leg's entries and links (#7122). The rest
//! leg of a 3-D pocket is planned on a path of its own, so its clearance
//! checks see no feed of the coarse leg that runs before it in the same
//! program; the verifier reads the joined path and holds the post where a
//! ramp of the one crosses a ramp of the other at one depth. This asks
//! the verifier's own pair law of the joined moves, so only a feed that
//! the post would be held for is turned away.
//!
//! Provenance: this crate's crossing law (`verify::crossed_pairs`) read
//! over two legs; standard roughing practice. No vendor material.

use crate::cl::{Move, MoveKind, PathBuilder, Toolpath};
use crate::geo2d::Point2;
use crate::geometry::Point3;
use crate::machining2d::moves_cross_prior;
use crate::verify::crossed_pairs;

/// The chord tolerance that `verify` reads the crossing law at, mm.
const READ_TOL: f64 = 0.01;

/// Does a feed of `new` cross a feed of the coarse leg at a shared depth?
/// The band test runs first: it is cheap, and the law runs only where two
/// bands meet.
pub(super) fn crosses(new: &[Move], coarse: &[Move]) -> bool {
    if coarse.is_empty() || !moves_cross_prior(new, coarse) {
        return false;
    }
    let old = coarse.len();
    let path = Toolpath::new(coarse.iter().chain(new).cloned().collect());
    crossed_pairs(&path, READ_TOL).iter().any(|&[a, b]| a < old && b >= old)
}

/// The keep-down link from the tool's point to `to` on the plane `z`,
/// asked the same: a link on a plane that the coarse leg also cut.
pub(super) fn link_crosses(b: &PathBuilder, to: Point2, z: f64, coarse: &[Move]) -> bool {
    let at = b.at();
    crosses(&[Move::new(MoveKind::Feed, Point3::new(at.x, at.y, z), Point3::new(to.x, to.y, z), None)], coarse)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(a: (f64, f64, f64), b: (f64, f64, f64)) -> Move {
        Move::new(MoveKind::Feed, Point3::new(a.0, a.1, a.2), Point3::new(b.0, b.1, b.2), Some(100.0))
    }

    #[test]
    fn a_ramp_over_a_coarse_ramp_crosses_only_at_one_depth() {
        let coarse = [feed((-5.0, 0.0, 1.0), (5.0, 0.0, 0.0))];
        // Both pass (0, 0) at Z 0.5.
        assert!(crosses(&[feed((0.0, -5.0, 1.0), (0.0, 5.0, 0.0))], &coarse));
        // The bands overlap, but this one passes (0, 0) at Z 0.8.
        let over = [feed((0.0, -5.0, 1.0), (0.0, 5.0, 0.6))];
        assert!(moves_cross_prior(&over, &coarse), "the band test alone would refuse it");
        assert!(!crosses(&over, &coarse));
        assert!(!crosses(&[feed((0.0, -5.0, 1.0), (0.0, 5.0, 0.0))], &[]), "no coarse leg");
    }

    #[test]
    fn a_link_crosses_a_coarse_cut_on_its_own_plane_only() {
        let coarse = [feed((-5.0, 0.0, 1.0), (5.0, 0.0, 1.0))];
        let b = PathBuilder::new(Point3::new(0.0, -5.0, 1.0));
        assert!(link_crosses(&b, Point2::new(0.0, 5.0), 1.0, &coarse));
        assert!(!link_crosses(&b, Point2::new(0.0, 5.0), 0.5, &coarse));
    }
}
