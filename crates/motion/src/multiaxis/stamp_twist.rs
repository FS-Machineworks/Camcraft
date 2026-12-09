//! The swarf pose on a TWISTED ruling (#5793). On a developable flank
//! the tool lies on the ruling and its flank is tangent all along it.
//! On a ruled surface that is not developable the normal turns about
//! the ruling ([`super::twist`]), so a flank laid on the ruling at the
//! ball's contact stands `r(1 - cos phi)` in the surface farther along
//! it. The ball's own path is the plan's and cuts the flank at the
//! plan's tolerance under any pose about its centre; what the pose
//! must prove is that the FLANK above the ball is in air.
//!
//! So the pose starts on the ruling and is lifted off it, toward the
//! contact normal, by the smallest angle of a fixed ladder at which
//! the flank proof ([`column_clear`]) holds: the
//! lift moves the flank off the surface in proportion to the distance
//! along it, and the twist error grows with the square of that
//! distance, so a small lift clears a moderate twist. A station where
//! no lift of the ladder is proved refuses the path by name - a flank
//! is never posted in the part.
//!
//! Provenance: re-positioning a cylindrical cutter on a non-developable
//! ruled surface, off the pose that is tangent at one point, to remove
//! the interference is the subject of the published flank-milling
//! literature (Liu, "Five-axis NC cylindrical milling of sculptured
//! surfaces", Computer-Aided Design 27, 1995; Redonnet, Rubio, Dessein,
//! "Side milling of ruled surfaces: optimum positioning of the milling
//! cutter and calculation of interference", International Journal of
//! Advanced Manufacturing Technology 14, 1998). The lift ladder and the
//! sampled-column proof are our own design notes, on this codebase's
//! own flank sweep. No vendor material consulted.

use crate::geometry::Point3;
use crate::machining2d::GenError;

use super::stamp::Station;
use super::stamp_link::{flank_clear, flank_floor, ruled_sign, SIN_MIN};
use super::stamp_pose::{Mesh, Ruled};

/// The lifts tried, degrees off the ruling toward the contact normal,
/// smallest first. The last one is the widest pose still read as lying
/// with the blade (the ten-degree band of [`SIN_MIN`]).
pub(super) const LIFTS_DEG: [f64; 9] = [0.0, 0.25, 0.5, 1.0, 2.0, 3.0, 5.0, 7.5, 10.0];

/// The share of the plan's tolerance the SAMPLES of the flank proof
/// may spend; the rest is the sampling's own ([`column_clear`]).
const PROOF_SHARE: f64 = 0.5;

/// The flank proof of a twisted pose: the whole column from the ball
/// centre `c` along `a` stands at least `r - tol` from every facet,
/// not only its samples. Two samples `h` apart that both stand `m`
/// from a point leave every point of the segment between them at
/// least `sqrt(m^2 - h^2/4)` from it (the two spheres of radius `m`
/// cover the capsule of that radius), so samples floored at `m = r -
/// tol/2` and stepped at `h = 2 sqrt(m^2 - (r - tol)^2)` prove the
/// column to the tolerance. The half-radius step of [`flank_clear`]
/// alone lets a rim edge stand `r(1 - cos(asin(1/4)))` - three hundredths
/// of the radius - inside the flank between two samples. A zero
/// tolerance has no such step and fails closed.
///
/// The first stretch `(0, h/2]` is proved by the strict lead sample at
/// `h/2` together with the ball centre itself: the plan's ball stands
/// at least `r - tol` from the part at `c`, and the squared distance
/// from a point to the column is a parabola in `s` with unit
/// curvature, so with `(h/2)^2 = m^2 - (r - tol)^2` its least value on
/// `[0, h/2]` is at `s = 0` (#6023 quick pass: without the lead sample
/// a rim point stood `0.063 mm` inside the flank at `r = 3`, `tol =
/// 0.05`, between the centre and the first sample).
pub(super) fn column_clear(c: Point3, a: [f64; 3], r: f64, tol: f64, mesh: &Mesh) -> bool {
    let tol = tol.max(0.0);
    let goal = (r - tol).max(1e-6);
    let min = (r - tol * PROOF_SHARE).max(1e-6);
    let step = 2.0 * (min * min - goal * goal).max(0.0).sqrt();
    if !(step.is_finite() && step > 0.0) {
        return false;
    }
    flank_floor(c, a, r, min, step.min(r * 0.5), true, mesh.facets, mesh.boxes, &mesh.bounds)
}

/// The flank proof of any pose a swarf station states (#6023 quick
/// pass): on a region that holds a twisted ruling, the hold, the lean
/// law's fallback and the facet-plane ruling answer to the same column
/// proof as the twisted pose ([`column_clear`]), so no station of a
/// twisted program rests on the half-radius samples alone. A
/// developable region keeps [`flank_clear`] unchanged.
pub(super) fn pose_clear(c: Point3, a: [f64; 3], r: f64, rl: Ruled, mesh: &Mesh) -> bool {
    if rl.twist.is_empty() {
        flank_clear(c, a, r, rl.tol, mesh.facets, mesh.boxes, &mesh.bounds)
    } else {
        column_clear(c, a, r, rl.tol, mesh)
    }
}

/// A ruling this far off level is signed by its own slope (up, never
/// down); a level one has no slope to read and takes the continuity
/// rule of the developable pose ([`ruled_sign`]).
const LEVEL_Z: f64 = 1e-3;

/// The pose of one station whose contact facet holds a twisted ruling
/// `d` (unit), with contact normal `n`. `Ok(None)` when the contact is
/// not on the flank (an edge under the ball, or the ruling seen head
/// on): the lean law and its fallback speak for it, as they do for the
/// developable pose. `Err` when the flank is proved in air at no lift.
#[allow(clippy::too_many_arguments)] // one station's flat read
pub(super) fn pose(
    s: &Station,
    mesh: &Mesh,
    r: f64,
    rl: Ruled,
    n: Point3,
    d: [f64; 3],
    held: [f64; 3],
    last_lean: Option<[f64; 3]>,
) -> Result<Option<[f64; 3]>, GenError> {
    let d = Point3::new(d[0], d[1], d[2]);
    let dn = d.dot(n);
    let d3 = Point3::new(d.x - n.x * dn, d.y - n.y * dn, d.z - n.z * dn);
    let l = d3.dot(d3).sqrt();
    if !(l.is_finite() && l > SIN_MIN && dn.abs() <= SIN_MIN) {
        return Ok(None);
    }
    let t = Point3::new(d3.x / l, d3.y / l, d3.z / l);
    let a0 = if t.z > LEVEL_Z {
        [t.x, t.y, t.z]
    } else if t.z < -LEVEL_Z {
        [-t.x, -t.y, -t.z]
    } else {
        ruled_sign(t, held, last_lean)
    };
    for deg in LIFTS_DEG {
        let (sn, cs) = deg.to_radians().sin_cos();
        let a = [cs * a0[0] + sn * n.x, cs * a0[1] + sn * n.y, cs * a0[2] + sn * n.z];
        if a[2] >= -1e-9 && column_clear(s.to, a, r, rl.tol, mesh) {
            return Ok(Some(a));
        }
    }
    Err(GenError::Invalid(format!(
        "swarf pose at move {} (ball centre {:.2}, {:.2}, {:.2}): the ruling [{:.3} {:.3} {:.3}] \
         is twisted, and a flank on it stands in the part at every lift up to {:.0} deg off it \
         (tolerance {:.3} mm) - refused: the twist error of this flank is past the tolerance; \
         loosen the tolerance or finish it with 5-Axis Parallel or Scallop",
        s.mv,
        s.to.x,
        s.to.y,
        s.to.z,
        a0[0],
        a0[1],
        a0[2],
        LIFTS_DEG[LIFTS_DEG.len() - 1],
        rl.tol
    )))
}
