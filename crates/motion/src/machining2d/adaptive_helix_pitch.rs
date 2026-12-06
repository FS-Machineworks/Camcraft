//! The pitch of the helix entry of 2D Adaptive (#5671). The plan reads its
//! entry bore as cut to full depth, but the helix leaves a ramp ring: the
//! lap that follows it removes up to one pitch of depth across the cutter in
//! one flat pass. A pitch that is shallow enough keeps that lap inside the
//! cap that the planner itself allows (`OVERLOAD_CAP` x the optimal load).
//! One law holds for each pitch that the entry or a level transition can
//! use: the law of the entry, a stated pitch and a stated helix angle. A cap
//! pitch that needs more turns than a bore can post is refused by name,
//! never raised above the cap.
//!
//! Provenance: our own reading of the lap's chip section (the radial width
//! of the optimal load times the depth of the level); no vendor material.

use super::adaptive::OVERLOAD_CAP;
use super::gen_error::GenError;
use super::pocket::PocketParams;
use super::pocket_strategy::PocketStrategy;
use crate::entry::Entry3D;
use crate::links::helix_turns;

/// The pocket's params with each helix pitch held under the lap cap, and the
/// note that says so. `None` where the law changes nothing: not an Adaptive
/// helix entry, or each pitch is already inside the cap.
pub(super) type Capped = (PocketParams, String);

/// The most volume that the lap may take for each mm of its path, divided by
/// the width of the cutter and the depth of the level: the cap pitch (mm).
fn cap_pitch(p: &PocketParams) -> Option<f64> {
    let depth = p.stepdown.min(p.top_z - p.bottom_z);
    let cap = OVERLOAD_CAP * p.optimal_load * depth;
    (cap.is_finite() && cap > 0.0).then_some(cap)
}

/// Hold each pitch of an Adaptive helix under the lap cap (see the module).
pub(super) fn capped(p: &PocketParams, strategy: PocketStrategy) -> Result<Option<Capped>, GenError> {
    let uses_helix = p.entry == Entry3D::Helix || p.links.transition == Some(Entry3D::Helix);
    if strategy != PocketStrategy::Adaptive || !uses_helix {
        return Ok(None);
    }
    let Some(cap) = cap_pitch(p) else { return Ok(None) };
    let a = &p.links.approach;
    // The pitch that the entry uses now: a stated angle, else a stated
    // pitch, else the entry's law (one turn for each helix diameter of drop).
    // A narrower helix radius only lowers the pitch of an angle.
    let entry = match a.entry_pitch(p.helix_radius) {
        x if x > 0.0 => x,
        _ => 2.0 * p.helix_radius,
    };
    // A level transition uses its own stated pitch, else the same law.
    let transition = if p.links.helix_pitch > 0.0 { p.links.helix_pitch } else { 2.0 * p.helix_radius };
    if entry <= cap && transition <= cap {
        return Ok(None);
    }
    // The cap pitch must be postable: its turns over the whole descent.
    if helix_turns(p.clearance_z - p.bottom_z, p.helix_radius, cap).is_none() {
        return Err(GenError::Invalid(format!(
            "adaptive: the helix entry needs a pitch of at most {cap:.4} mm to keep the lap that follows it inside the load cap, which asks more turns than a helix can post; use a ramp or plunge entry, or a deeper level"
        )));
    }
    let mut out = *p;
    out.links.approach.helix_pitch = cap;
    out.links.approach.helix_angle = 0.0;
    out.links.helix_pitch = cap;
    let note = format!(
        "adaptive: helix pitch held at {cap:.3} mm (it was {:.3} mm for the entry, {:.3} mm for a level change) so that the lap after the helix stays inside the load cap",
        entry,
        transition
    );
    Ok(Some((out, note)))
}
