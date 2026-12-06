//! The pitch of the helix entry of 2D Adaptive (#5671). The plan reads its
//! entry bore as cut to full depth, but the helix leaves a ramp ring: the
//! lap that follows it removes up to one pitch of depth across the cutter in
//! one flat pass. A pitch that is shallow enough keeps that lap inside the
//! cap that the planner itself allows (`OVERLOAD_CAP` x the optimal load).
//!
//! Provenance: our own reading of the lap's chip section (the radial width
//! of the optimal load times the depth of the level); no vendor material.

use super::adaptive::OVERLOAD_CAP;
use super::pocket::PocketParams;
use super::pocket_strategy::PocketStrategy;
use crate::entry::Entry3D;

/// The least pitch that the cap law sets, in mm: below it the helix would
/// ask more turns than any bore can post.
const MIN_PITCH: f64 = 0.05;

/// The pocket's params with the helix pitch held under the lap cap, or
/// `None` where the law changes nothing: not an Adaptive helix entry, a
/// pitch or a helix angle the user set, or a default law that is already
/// shallower than the cap.
#[must_use]
pub(super) fn capped(p: &PocketParams, strategy: PocketStrategy) -> Option<PocketParams> {
    let a = &p.links.approach;
    let uses_helix = p.entry == Entry3D::Helix || p.links.transition == Some(Entry3D::Helix);
    if strategy != PocketStrategy::Adaptive || !uses_helix || a.helix_pitch > 0.0 || a.helix_angle > 0.0 || p.links.helix_pitch > 0.0 {
        return None;
    }
    let depth = p.stepdown.min(p.top_z - p.bottom_z);
    let cap = OVERLOAD_CAP * p.optimal_load * depth;
    let law = 2.0 * p.helix_radius;
    if !(cap.is_finite() && law.is_finite() && cap < law) {
        return None;
    }
    let pitch = cap.max(MIN_PITCH);
    let mut out = *p;
    out.links.approach.helix_pitch = pitch;
    out.links.helix_pitch = pitch;
    Some(out)
}
