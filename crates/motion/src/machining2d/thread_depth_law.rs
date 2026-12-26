//! The least depth of a milled thread (#9122): the ride's lead-in arc climbs before the helix starts, so a thread not deeper than that climb has its whole helix above the top of its hole or boss, and cuts no turn.
//!
//! Provenance: plane geometry of the arcs [`super::thread_ride`] posts, at
//! the helix's own axial rate per unit of path (public handbook thread
//! milling, as [`super::thread_mill`] cites it); our own derivation.

use crate::geometry::Point3;

use super::face::GenError;
use super::thread_mill::{ThreadHole, ThreadParams};

/// How far below the feature's top the helix must start, mm: the last
/// digit of a posted millimetre coordinate, so that a helix that is below
/// the top here is below it in the program.
const LEAST_START: f64 = 0.001;

/// The axial travel of the lead arc in a hole: the semicircle from the
/// axis, a quarter of the `lead`.
pub(super) fn hole_climb(lead: f64) -> f64 {
    lead * 0.25
}

/// The axial travel of the lead arc of a pass on the centre circle `rho`:
/// [`hole_climb`] in a hole; beside a boss a quarter arc of the tool's own
/// radius, at the helix's rate per unit of path.
pub(super) fn lead_z(p: &ThreadParams, rho: f64) -> f64 {
    if p.external { p.lead() * p.tool_diameter * 0.5 / (4.0 * rho) } else { hole_climb(p.lead()) }
}

/// The lowest height the tool tip reaches in `x`: its floor, or past it by
/// the break-through on a through hole (#9142: `ThreadParams::run_past`).
pub(super) fn tip_floor(p: &ThreadParams, x: &ThreadHole) -> f64 {
    if x.through { x.floor_z - p.run_past() } else { x.floor_z }
}

/// Refuses, by name, a thread whose helix does not start below the top of
/// its feature. Each pass, start and hand rides between the same heights,
/// and the lowest row of a multi-form mill is at the tip, so this one
/// height decides for the whole feature. Asked by the validation, before a
/// path is made.
pub(super) fn deep_enough(p: &ThreadParams, x: &ThreadHole) -> Result<(), GenError> {
    let r = p.tool_diameter * 0.5;
    let rise = p
        .passes
        .depths(p.depth(), p.infeed)
        .into_iter()
        .map(|d| lead_z(p, if p.external { x.radius + r - d } else { x.radius - r + d }))
        .fold(0.0, f64::max);
    let depth = x.top_z - tip_floor(p, x);
    if depth - rise >= LEAST_START - 1e-9 {
        return Ok(());
    }
    // Rounded up, so that the stated depth is one that passes.
    let least = ((rise + LEAST_START) * 1000.0 - 1e-6).ceil() / 1000.0;
    let what = if p.external { "boss" } else { "hole" };
    Err(GenError::invalid_at(
        format!(
            "the thread at ({}, {}) is {depth:.3} mm deep, and the lead-in arc of a thread with a {:.3} mm lead climbs {rise:.3} mm - \
             no turn of it would be below the top of the {what}; cut the thread at least {least:.3} mm deep",
            x.xy.x,
            x.xy.y,
            p.lead()
        ),
        Point3::new(x.xy.x, x.xy.y, x.top_z),
    ))
}
