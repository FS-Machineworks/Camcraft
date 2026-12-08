//! A thread below a counterbore step (#6125): recognition folds a
//! counterbored hole into one record, its narrow radius and its full
//! height, and calls it `stepped`. The thread mill's kernel refuses such
//! a record, because it cannot tell where the narrow bore starts. This
//! module reads that start from the model: the top of the narrow wall
//! that runs unbroken down to the thread's floor. The thread then starts
//! there, at the step floor, and threads the narrow bore only. A step
//! that the mill's teeth could reach (any of the model inside the
//! thread's major circle above that start) and a narrow bore with no
//! full turn of thread in it stay refused by name.
//!
//! Provenance: public machine-tool handbook practice (a tapped hole under
//! a counterbore is threaded from the counterbore floor down); the model
//! reading is our own design. No vendor material consulted.

use crate::geometry::Triangle;
use super::face::GenError;
use super::thread_mill::{ThreadHole, ThreadParams};
use crate::verify::WALL_SAG;

/// How far a narrow-wall vertex may stand off the record's radius, mm:
/// recognition's circle-fit tolerance (0.02) plus the lattice snap.
const R_TOL: f64 = 0.03;
/// A facet whose normal leans further than this along the axis is a
/// cap (a step floor, a cone), not the wall: recognition's own bound.
const WALL_NZ: f64 = 0.7;
const Z_TOL: f64 = 1e-6;

/// Resolve every stepped internal hole of `plan` against the model
/// `facets`: its thread starts at the top of the narrow bore, and the
/// hole is no longer stepped for the kernel. Why one cannot be threaded,
/// by name, otherwise. Other holes and an external thread are untouched.
pub fn resolve_thread_steps(facets: &[Triangle], plan: &mut ThreadParams) -> Result<(), GenError> {
    if plan.external {
        return Ok(());
    }
    let (depth, pitch) = (plan.depth(), plan.pitch);
    for h in plan.holes.iter_mut().filter(|h| h.stepped) {
        let mouth = crate::geometry::Point3::new(h.xy.x, h.xy.y, h.top_z);
        let at = |m: String| GenError::invalid_at(m, mouth);
        // `+ 0.0`: a recognised axis at -0 is named at 0.
        let (x, y, d) = (h.xy.x + 0.0, h.xy.y + 0.0, h.radius * 2.0);
        let Some(top) = narrow_top(facets, h) else {
            return Err(at(format!(
                "the stepped hole at ({x:.3}, {y:.3}): its {d:.3} mm bore does not run unbroken down to the \
                 thread's floor at z {:.3} - thread milling cuts only a bore it can see",
                h.floor_z
            )));
        };
        if top < h.top_z - Z_TOL {
            if top - h.floor_z < pitch {
                return Err(at(format!(
                    "the thread at ({x:.3}, {y:.3}) reaches into the step: its {d:.3} mm bore ends at z {top:.3}, \
                     less than one {pitch} mm pitch above the thread's floor at z {:.3}",
                    h.floor_z
                )));
            }
            let major = h.radius + depth;
            if let Some(z) = step_inside(facets, h, top, major + WALL_SAG) {
                return Err(at(format!(
                    "the step above the thread at ({x:.3}, {y:.3}) stands inside the thread's {:.3} mm major \
                     diameter at z {z:.3} - the mill's teeth would cut it",
                    major * 2.0
                )));
            }
            h.top_z = top;
        }
        h.stepped = false;
    }
    Ok(())
}

/// The top of the narrow wall of `h` that runs unbroken from the
/// thread's floor up, or `None` when no such wall reaches the floor.
fn narrow_top(facets: &[Triangle], h: &ThreadHole) -> Option<f64> {
    let off = |p: crate::geometry::Point3| ((p.x - h.xy.x).hypot(p.y - h.xy.y) - h.radius).abs();
    let mut spans: Vec<(f64, f64)> = facets
        .iter()
        .filter(|t| t.normal().z.abs() < WALL_NZ && [t.a, t.b, t.c].iter().all(|p| off(*p) <= R_TOL))
        .map(|t| (t.a.z.min(t.b.z).min(t.c.z), t.a.z.max(t.b.z).max(t.c.z)))
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite())
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut run: Option<(f64, f64)> = None;
    for (lo, hi) in spans {
        run = match run {
            Some((rl, rh)) if lo <= rh + Z_TOL => Some((rl, rh.max(hi))),
            Some((rl, rh)) if rl <= h.floor_z + Z_TOL && rh >= h.floor_z - Z_TOL => break,
            _ => Some((lo, hi)),
        };
    }
    run.filter(|(rl, rh)| *rl <= h.floor_z + Z_TOL && *rh >= h.floor_z - Z_TOL).map(|(_, rh)| rh)
}

/// The lowest model vertex above the narrow bore's `top`, up to the
/// hole's mouth, that stands inside `reach` of the axis, or `None`.
fn step_inside(facets: &[Triangle], h: &ThreadHole, top: f64, reach: f64) -> Option<f64> {
    facets
        .iter()
        .flat_map(|t| [t.a, t.b, t.c])
        .filter(|p| p.z > top + Z_TOL && p.z <= h.top_z + Z_TOL)
        .filter(|p| (p.x - h.xy.x).hypot(p.y - h.xy.y) < reach)
        .map(|p| p.z)
        .fold(None, |lo: Option<f64>, z| Some(lo.map_or(z, |l| l.min(z))))
}
