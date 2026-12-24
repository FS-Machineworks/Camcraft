//! #8529: a whole ring beside a "Do not touch" item that starts at a new
//! place. An item lower than the first level takes the room of the lead-in
//! from one level on, so that level's ring starts where the levels above
//! left stock standing. The entry then goes down one stepdown at a time
//! there; the plane above is read as open only where the posted cuts prove
//! it (`contour_avoid_stock`).
//! Provenance: our own stepdown law of #8397 on a closed ring; the input
//! of issue #8529. No vendor material consulted.

use crate::cl::PathBuilder;
use crate::entry::Entry3D;
use crate::geo2d::Point2;
use crate::links::Link;

use super::arcs::{Seg, push_segs};
use super::contour_avoid_piece::AvoidSink;
use super::contour_avoid_stock::stock_planes;
use super::contour_comp;
use super::contour_entry::{Engage, OpenedArc, flatten, say};
use super::contour_step::{Step, engage_level};
use super::face::GenError;
use super::ring::dist;

/// One level's ring as it was fitted: the lead-in from `e2`, the walk
/// along `poly` and the lead-out.
pub(super) struct RingCut<'a> {
    pub e2: Point2,
    pub poly: &'a [Point2],
    pub lead: &'a [Seg],
    pub walk: &'a [Seg],
    pub out: &'a [Seg],
    pub z: f64,
    /// Where the dive at `e2` stops: the level, or the lead height over it.
    pub lead_top: f64,
    pub arm: Entry3D,
    /// Does `e2` stand in the bore side's entry room?
    pub inside: bool,
}

/// The plane that the ring's start was stepped down to, and the plane of
/// the traverse to it.
#[derive(Clone, Copy)]
pub(super) struct Stepped {
    pub prev_z: f64,
    pub plane: f64,
}

/// Cut the lead-in and the lead-out of `c` one stepdown at a time where
/// the levels above left stock under them (the walk as well, where it is
/// not opened or does not close). `None`, and nothing posted, where the
/// level is within one stepdown of the opened stock already.
pub(super) fn step_to_start(
    b: &mut PathBuilder,
    eng: &Engage,
    c: &RingCut,
    hop_z: f64,
    sink: &mut AvoidSink,
    arc: &mut Option<OpenedArc>,
) -> Result<Option<Stepped>, GenError> {
    let p = eng.p;
    let (Some(&start), Some(&end)) = (c.poly.first(), c.poly.last()) else {
        return Ok(None);
    };
    let (lead, walk, out) = (flatten(c.e2, c.lead), flatten(start, c.walk), flatten(end, c.out));
    sink.opened.read(b.moves());
    let (top, tool_r) = (p.entry_top(), p.tool_diameter * 0.5);
    let planes_to = |paths: &[&[Point2]], z: f64| stock_planes(&sink.opened, top, p.stepdown, tool_r, paths, z);
    let walk_shut = planes_to(&[&walk], c.z).len() > 1;
    // The lead height keeps the start of each level's lead-in that much
    // higher, thus the lead-in is judged from there.
    if !walk_shut && planes_to(&[&out], c.z).len() <= 1 && planes_to(&[&lead], c.lead_top).len() <= 1 {
        return Ok(None);
    }
    let mut planes = planes_to(&[&lead, &walk, &out], c.z);
    planes.pop();
    if planes.is_empty() {
        return Ok(None);
    }
    if contour_comp::wanted(p) {
        return Err(contour_comp::refused_as(
            p,
            format!(
                "the ring at Z {:.3} starts at ({:.3}, {:.3}) beside a protected 'Do not touch' item, over stock that no level above cut",
                c.z, c.e2.x, c.e2.y
            ),
        )
        .with_ghost_moves(b.moves()));
    }
    say(
        &mut sink.lead_notes,
        format!(
            "entry: the ring at Z {:.3} starts at ({:.3}, {:.3}) beside 'Do not touch', where the levels above left stock - its start is cut one stepdown at a time",
            c.z, c.e2.x, c.e2.y
        ),
    );
    let plane = if p.links.level == Link::Retract && !sink.first_entry { hop_z } else { p.clearance_z };
    let whole = walk_shut || dist(start, end) > 1e-6;
    let mut prev = None;
    for z in planes {
        let step = Step {
            arm: c.arm,
            e2: c.e2,
            z,
            prev_z: prev.unwrap_or(p.clearance_z),
            first: sink.first_entry,
            opened: prev.is_some() && c.arm != Entry3D::Arc,
            inside: c.inside,
            tabbed: false,
            lead_top: z,
            uncut: None,
            rzi: usize::from(prev.is_some()),
            traverse: Some(plane),
        };
        engage_level(b, eng, &step, c.lead, c.walk, &mut sink.said, arc);
        sink.first_entry = false;
        push_segs(b, c.lead, z, p.links.approach.lead_feed(p.feed));
        if whole {
            push_segs(b, c.walk, z, p.feed);
        }
        push_segs(b, c.out, z, p.feed);
        prev = Some(z);
    }
    Ok(prev.map(|prev_z| Stepped { prev_z, plane }))
}
