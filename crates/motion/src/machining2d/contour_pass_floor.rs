//! #8368: the depth law of a 2D Contour keep-down pass link. A ring-to-ring
//! feed at a level stays down only where the stock above it is at most one
//! stepdown thick: on the path's first level (the drop from the entry top),
//! or where a level above already fed the same way within one stepdown.
//! Elsewhere the level above lifted on that way (or took another one), the
//! stock there stands at full height, and the link lifts instead. Provenance:
//! our own law (the axial engagement of a flat end mill is the stock it
//! meets above its tip); no vendor material consulted.

use crate::cl::{Move, MoveKind};
use crate::geo2d::Point2;

use super::contour::ContourParams;

/// The keep-down link would feed through stock that no level above cut.
pub(crate) const UNCUT_ABOVE: &str =
    "staying down would have fed through stock that the level above did not cut on that way";

/// Two link ends this near (mm) in XY are the same place.
const SAME: f64 = 1e-6;
/// Slack (mm) on the one-stepdown drop.
const SLACK: f64 = 1e-6;

/// Is the stock over the straight feed from `a` to `e` at `z` at most one
/// stepdown thick? `moves` is the path so far.
pub(super) fn cut_above(p: &ContourParams, moves: &[Move], a: Point2, e: Point2, z: f64) -> bool {
    let step = p.stepdown + SLACK;
    if p.entry_top() - z <= step {
        return true;
    }
    let near = |q: crate::geometry::Point3, r: Point2| (q.x - r.x).hypot(q.y - r.y) <= SAME;
    moves.iter().any(|m| {
        m.kind == MoveKind::Feed
            && m.arc.is_none()
            && (m.from.z - m.to.z).abs() <= SLACK
            && m.from.z > z + SLACK
            && m.from.z - z <= step
            && near(m.from, a)
            && near(m.to, e)
    })
}

#[cfg(test)]
#[path = "contour_pass_depth_tests.rs"]
mod depth_tests;
