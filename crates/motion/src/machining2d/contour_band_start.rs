//! #9037: the start of a ring in a later depth band. The bands above can
//! have stayed down on the ring, or led in at a different place, so the
//! stock beside the ring stands several stepdowns high where this band
//! leads in and out. The leads (and the lane of a wall arc) are then cut
//! one stepdown at a time before the level itself is entered. The posted
//! cuts alone say what is open (`contour_avoid_stock`).
//!
//! Provenance: our own stepdown law of #8397 and #8529, on the wall side of
//! a whole-model contour; the inputs of issue #9037. No vendor material
//! consulted.

use crate::cl::{MoveKind, PathBuilder};
use crate::entry::Entry3D;
use crate::entry_arc::seg_dir;
use crate::geo2d::Point2;
use crate::links::Link;

use super::arcs::push_segs;
use super::contour_avoid_start::{RingCut, Stepped};
use super::contour_avoid_stock::{Opened, stock_planes};
use super::contour_comp;
use super::contour_entry::{Engage, OpenedArc, flatten, say, wall_arc_to, wall_arc_top};
use super::contour_params::ContourParams;
use super::contour_step::{Said, Step, engage_level};
use super::face::GenError;
use super::ring::dist;

/// Cut the leads of `c`, the first level of its ring in this band, one
/// stepdown at a time where the bands above left stock under them. `None`,
/// and nothing posted, where nothing is cut yet or the level is within one
/// stepdown of the opened stock. `begins`: `c` is the untabbed wall-side
/// start of its ring in this band. `first`: the tool stands at clearance.
#[allow(clippy::too_many_arguments)]
pub(super) fn open_band_start(
    b: &mut PathBuilder,
    eng: &Engage,
    c: &RingCut,
    begins: bool,
    opened: &mut Opened,
    (first, hop_z): (bool, f64),
    said: &mut Said,
    notes: &mut Vec<String>,
    arc: &mut Option<OpenedArc>,
) -> Result<Option<Stepped>, GenError> {
    let p = eng.p;
    let (Some(&start), Some(&end)) = (c.poly.first(), c.poly.last()) else {
        return Ok(None);
    };
    if !begins || c.lead.is_empty() && c.out.is_empty() || b.moves().iter().all(|m| m.kind == MoveKind::Rapid) {
        return Ok(None);
    }
    opened.read(b.moves());
    let paths = [flatten(c.e2, c.lead), flatten(end, c.out), arc_lane(eng, c)];
    let paths: Vec<&[Point2]> = paths.iter().filter(|l| !l.is_empty()).map(Vec::as_slice).collect();
    let mut planes = stock_planes(opened, p.entry_top(), p.stepdown, p.tool_diameter * 0.5, &paths, c.z);
    planes.pop();
    if planes.is_empty() {
        return Ok(None);
    }
    if contour_comp::wanted(p) {
        return Err(contour_comp::refused_as(
            p,
            format!(
                "the ring at Z {:.3} leads in at ({:.3}, {:.3}) over stock that no depth band above cut",
                c.z, c.e2.x, c.e2.y
            ),
        )
        .with_ghost_moves(b.moves()));
    }
    say(
        notes,
        format!(
            "entry: the ring at Z {:.3} leads in at ({:.3}, {:.3}) where the depth bands above left stock - its leads are cut one stepdown at a time",
            c.z, c.e2.x, c.e2.y
        ),
    );
    let plane = if p.links.level == Link::Retract && !first { hop_z } else { p.clearance_z };
    said.ridges.over = false; // these passes are flat, over no ridge
    let mut prev = None;
    for &z in &planes {
        let arced = c.arm == Entry3D::Arc
            && !c.lead.is_empty()
            && wall_arc_to(b, eng, arc, c.e2, z, wall_arc_top(p, &[z], 0, hop_z), 1, hop_z, c.lead.first()).is_ok();
        if !arced {
            let step = Step {
                arm: c.arm,
                e2: c.e2,
                z,
                prev_z: prev.unwrap_or(p.clearance_z),
                first: first && prev.is_none(),
                opened: false,
                inside: false,
                tabbed: false,
                lead_top: z,
                uncut: None,
                rzi: usize::from(prev.is_some()),
                traverse: Some(plane),
            };
            engage_level(b, eng, &step, c.lead, c.walk, said, arc);
        }
        said.ridges.lead_in(b, c.lead, c.e2, z, p.links.approach.lead_feed(p.feed));
        if dist(start, end) > 1e-6 {
            push_segs(b, c.walk, z, p.feed);
        }
        push_segs(b, c.out, z, p.feed);
        prev = Some(z);
    }
    Ok(prev.map(|prev_z| Stepped { prev_z, plane }))
}

/// The arm that enters a ring where a band starts it: the asked entry on the
/// path's first engagement, the wall arc where the transition is one, else
/// the asked entry again after another ring of the level (`ring_entry` reads
/// the same). `after_ring`: another ring was the last cut, at this level.
pub(super) fn band_arm(p: &ContourParams, first: bool, after_ring: bool) -> Entry3D {
    let arm = p.links.arm(p.entry);
    if first || after_ring && arm != Entry3D::Arc { p.entry } else { arm }
}

/// The line that a wall arc of the nominal radius comes down over: from
/// `e2` back along the lead-in. Empty where no wall arc is asked.
fn arc_lane(eng: &Engage, c: &RingCut) -> Vec<Point2> {
    let r = eng.p.links.approach.arc_nominal(eng.p.tool_diameter);
    match c.lead.first().and_then(|s| seg_dir(c.e2, s)) {
        Some(d) if c.arm == Entry3D::Arc && r.is_finite() => {
            let u = super::contour::unit(d.x, d.y);
            vec![c.e2, Point2::new(c.e2.x - u.x * r, c.e2.y - u.y * r)]
        }
        _ => Vec::new(),
    }
}
