//! The ridges that a contour's vertical lead-ins leave (#8925), read across
//! rings, levels and depth bands.
//!
//! A dive that stops at the lead-in height descends along the lead-in
//! (M11.3 C) and leaves a ridge under it. A later flat lead-in there cuts
//! the ridge and a full stepdown in one move, so a level below enters by a
//! dive that stops at the height again, whatever ring was cut before it.
//!
//! Provenance: our own axial engagement law over the lead-in vocabulary of
//! published CAM practice; no vendor material consulted.

use crate::cl::PathBuilder;
use crate::entry::Entry3D;
use crate::geo2d::Point2;

use super::arcs::{Seg, push_segs};
use super::contour_entry::{flatten, say};
use super::contour_entry_arc::seg_dist;
use super::contour_params::{ContourParams, Side};
use super::lead_ext::push_lead_down;

/// How near a later lead-in runs to an earlier one that it cuts again (mm).
const SAME_LINE: f64 = 1e-3;

/// One vertical lead-in: its line, and the plane that it descended to.
struct Ridge {
    line: Vec<Point2>,
    z: f64,
}

/// The ridges that stand on the path so far.
#[derive(Default)]
pub(super) struct Ridges(Vec<Ridge>);

impl Ridges {
    /// How the lead-in `lead` from `e2` onto `z` is entered: the arm, where
    /// its dive stops (`lead_top`, as the caller has it), and whether a ridge
    /// of a level above stands under it. Over a ridge only a dive that stops
    /// at the lead-in height cuts one stepdown, so another arm stands down
    /// there, by name, and the dive stops at the height whatever the caller
    /// read from the asked arm.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn enter(
        &self,
        p: &ContourParams,
        arm: Entry3D,
        e2: Point2,
        lead: &[Seg],
        (z, lead_top): (f64, f64),
        k: usize,
        notes: &mut Vec<String>,
    ) -> (Entry3D, f64, bool) {
        // The bore side dives in its room and lands on the plane; a cut
        // after a tab dives to the height already.
        if p.side == Side::Inside || k > 0 || self.0.is_empty() || lead.is_empty() {
            return (arm, lead_top, false);
        }
        let line = flatten(e2, lead);
        if !self.0.iter().any(|r| r.z > z + SAME_LINE && meet(&r.line, &line, p.tool_diameter)) {
            return (arm, lead_top, false);
        }
        if arm != Entry3D::Plunge {
            say(
                notes,
                format!(
                    "entry: the {arm:?} entry stands down at the lead-in ({:.3}, {:.3}) - a vertical lead-in above left a ridge there; the tool dives to the lead-in height instead",
                    e2.x, e2.y
                ),
            );
        }
        (Entry3D::Plunge, z + p.links.approach.lead_height, true)
    }

    /// Cut the lead-in onto `z`: along itself where the tool stands above
    /// `e2` (`true`), else flat. The record then has the ridge that it
    /// leaves, and no longer the ones that it cut.
    pub(super) fn lead_in(&mut self, b: &mut PathBuilder, lead: &[Seg], e2: Point2, z: f64, feed: f64) -> bool {
        let at = b.at();
        let sloped = at.x == e2.x && at.y == e2.y && at.z > z;
        if sloped {
            push_lead_down(b, lead, at.z, z, feed);
        } else {
            push_segs(b, lead, z, feed);
        }
        if sloped || !self.0.is_empty() {
            let line = flatten(e2, lead);
            self.0.retain(|r| r.z < z || !r.line.iter().all(|&q| segs(&line).any(|(a, b)| seg_dist(a, b, q) <= SAME_LINE)));
            if sloped && !lead.is_empty() {
                self.0.push(Ridge { line, z });
            }
        }
        sloped
    }
}

/// The segments of a line; a single point is one segment of no length.
fn segs(line: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    let point = (line.len() == 1).then(|| (line[0], line[0]));
    line.windows(2).map(|w| (w[0], w[1])).chain(point)
}

/// Do two lines come nearer to each other than `reach`?
fn meet(u: &[Point2], v: &[Point2], reach: f64) -> bool {
    let side = |a: Point2, b: Point2, c: Point2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    segs(u).any(|(a, b)| {
        segs(v).any(|(c, d)| {
            (side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0)
                || seg_dist(a, b, c).min(seg_dist(a, b, d)).min(seg_dist(c, d, a)).min(seg_dist(c, d, b)) < reach
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts(v: &[(f64, f64)]) -> Vec<Point2> {
        v.iter().map(|&(x, y)| Point2::new(x, y)).collect()
    }

    #[test]
    fn lines_meet_by_distance_and_by_crossing() {
        let a = pts(&[(0.0, 0.0), (100.0, 0.0)]);
        assert!(meet(&a, &pts(&[(50.0, -50.0), (50.0, 50.0)]), 1.0), "they cross far from each end");
        assert!(meet(&a, &pts(&[(50.0, 0.9), (50.0, 9.0)]), 1.0));
        assert!(!meet(&a, &pts(&[(50.0, 1.1), (50.0, 9.0)]), 1.0));
        assert!(meet(&a, &pts(&[(50.0, 0.5)]), 1.0), "a point is a line of no length");
        assert!(!meet(&a, &[], 1.0));
    }
}
