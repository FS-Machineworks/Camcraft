//! Contour level engagement: the bore-side entry arms (moved here from
//! `contour.rs` unchanged), the wall-side arc entry, and the closed-ring
//! seam law that keeps a lead-in and its lead-out from crossing.
//!
//! Provenance: the vertical-plane arc lead-in of general machining
//! practice (RS-274 / ISO 6983 circular interpolation in a vertical
//! plane, posted as one G18/G19 arc or, oblique, as chords - see
//! `entry_arc`) and the standard
//! multi-depth profile transition of published CAM practice: lead out,
//! retract to the retract plane, traverse, feed back in - or stay down
//! and link at feed where the link runs in air. Legality is
//! `lead_fit`'s sampled room law. No vendor material consulted.

use std::f64::consts::TAU;

use crate::cl::{MoveKind, PathBuilder};
use crate::entry::Entry3D;
use crate::entry_arc::{ArcLead, arc_lead_swept, push_arc_lead, push_vertical_arc, seg_dir};
use crate::geo2d::{Point2, Region};
use crate::geometry::Point3;

use super::arcs::{Seg, walk_tangent};
use super::contour::{ContourParams, Lead, air_side};
use super::fillet::Legal;
use super::lead_fit::{plan_leads, segs_hold, slack};
use super::levels::{Cert, Motion};
use super::ring::dist;

/// Everything a level's engagement reads, borrowed from `contour`.
pub(super) struct Engage<'a> {
    pub p: &'a ContourParams,
    pub center: &'a Region,
    pub cert: &'a Cert<'a>,
    pub plan: &'a [Vec<Point2>],
    pub m: &'a Motion,
    pub legal: &'a Legal<'a>,
    /// #7158: the moves of the radial bands cut before this one; a later
    /// band's helix keeps off their feeds (`contour_bore::helix_onto`).
    pub prior: &'a [crate::cl::Move],
}

/// The plane the wall-side arc descends from on level `zi`: the level
/// above (its floor), or - on the first level - one stepdown over it,
/// air by the generator's contract (nothing is engaged above `top_z`),
/// held under the hop plane (clearance where the hop plane IS the top).
pub(super) fn wall_arc_top(p: &ContourParams, zs: &[f64], zi: usize, hop_z: f64) -> f64 {
    match zi.checked_sub(1).and_then(|i| zs.get(i)) {
        Some(&above) => above,
        None => {
            let z = zs.first().copied().unwrap_or(p.top_z);
            let cap = if hop_z > z { hop_z } else { p.clearance_z };
            (z + p.stepdown).min(cap)
        }
    }
}

/// Intermediate depth steps from `lane_top` down to `z_top` in increments
/// of at most `stepdown`, when `lane_top > z_top + 1e-6`.
pub(super) fn arc_pre_steps(lane_top: f64, z_top: f64, stepdown: f64) -> Vec<f64> {
    let mut out = Vec::new();
    if !(lane_top.is_finite() && z_top.is_finite() && stepdown.is_finite() && stepdown > 0.0) {
        return out;
    }
    let mut cur = lane_top;
    while cur > z_top + 1e-6 {
        let next = (cur - stepdown).max(z_top);
        if next >= cur - 1e-9 {
            break;
        }
        out.push(next);
        cur = next;
    }
    out
}

/// #8267: standing stock top over an unopened bore-side `Arc` transition.
pub(super) fn bore_arc_top(
    p: &ContourParams,
    opened: Option<(Point2, f64)>,
    e2: Point2,
    prev_z: f64,
    first: bool,
    rzi: usize,
    arm: Entry3D,
) -> Option<f64> {
    if first || rzi == 0 || arm != Entry3D::Arc {
        return None;
    }
    let top = opened
        .filter(|(q, _)| dist(*q, e2) <= 1e-6)
        .map_or_else(|| p.entry_top(), |(_, pz)| pz);
    (top > prev_z + 1e-6).then_some(top)
}

/// Fit one wall-side arc entry without mutating the path.
fn wall_arc_fit(
    eng: &Engage,
    e2: Point2,
    z: f64,
    z_top: f64,
    first: Option<&Seg>,
) -> Result<ArcLead, &'static str> {
    let p = eng.p;
    let tol = slack(p);
    let holds = |a: Point2, q: Point2| segs_hold(eng.legal, a, &[Seg::Line(vec![q])], tol);
    let dir = first
        .and_then(|s| seg_dir(e2, s))
        .ok_or("the first cut has no direction to be tangent to")?;
    let a = &p.links.approach;
    let r = a.arc_nominal(p.tool_diameter);
    arc_lead_swept(e2, dir, z_top, z, r, a.arc_sweep_rad(), p.tolerance, holds)
}

/// Emit one fitted wall-side arc entry onto `b`.
fn wall_arc_push(b: &mut PathBuilder, eng: &Engage, z_top: f64, hop_z: f64, arc: &ArcLead) {
    let p = eng.p;
    let a = &p.links.approach;
    let s = arc.start;
    let cur = b.at();
    let lift = cur.z.max(hop_z);
    b.push(MoveKind::Rapid, Point3::new(cur.x, cur.y, lift), None);
    b.push(MoveKind::Rapid, Point3::new(s.x, s.y, lift), None);
    // #1559: over carried stock the rapid stops at the plunge height
    // above it; the plunge below feeds the rest.
    let over = if a.carries_stock(p.top_z) { p.entry_top() + a.plunge_height } else { p.top_z };
    let air = z_top.max(over).min(lift);
    b.push(MoveKind::Rapid, Point3::new(s.x, s.y, air), None);
    // The axial part of the drop (to the arc's top, under a sweep cap
    // lower still) answers the one plunge law (`plunge_law`).
    super::contour_link::guard(b, p, s, arc.top.min(z_top), p.entry_top(), "the arc entry's axial drop");
    if z_top < air {
        // #6262: this plunge is the wall arc's own drop, at the new arc
        // start, from the rapid's stop down to the arc. A centre-cutting
        // tool may take it; when that column is uncut it is a named
        // stand-in, the same note the ring link writes (#6254). The guard
        // above already refused a tool that may not plunge, and that
        // refusal is not also a stand-in.
        let tool_r = p.tool_diameter * 0.5;
        if a.center_cutting
            && p.over_stock(s)
            && crate::plunge_law::into_solid(b, s, z_top, p.entry_top(), tool_r)
        {
            super::entry_warn::contour_stand_in_dive(b, Entry3D::Arc, s, z_top);
        }
        b.push(MoveKind::Plunge, Point3::new(s.x, s.y, z_top), Some(p.plunge_feed));
    }
    push_vertical_arc(b, arc, a.descent_feed(p.feed), a.plunge(p.plunge_feed));
}

/// The wall-side arc entry (an outside wall, or the ring of a hole in
/// the section): a circular ramp in the vertical plane of the lead-in's
/// first move, tangent to it at `(e2, z)`, descending from `z_top`. Its
/// XY footprint is the straight chord from its start to `e2` (see
/// `entry_arc`), and that chord is proved on the legal side of the grown
/// region by `lead_fit`'s room law - the cutter center never enters the
/// part's tool-radius offset; uncut stock outside the part is fair to
/// cut.
///
/// #8267: when a lower level enters by `wall_arc` after an upper level
/// used a different entry (or a different `e2`), the arc lane above
/// `z_top` is still uncut; pre-step it in increments of `stepdown`
/// before descending from `z_top` to `z`. Nothing is pushed on `Err`:
/// the caller substitutes and says why.
#[allow(clippy::too_many_arguments)]
pub(super) fn wall_arc_to(
    b: &mut PathBuilder,
    eng: &Engage,
    opened: &mut Option<(Point2, f64)>,
    e2: Point2,
    z: f64,
    z_top: f64,
    rzi: usize,
    hop_z: f64,
    first: Option<&Seg>,
) -> Result<(), &'static str> {
    let lane_top = if rzi == 0 {
        z_top
    } else {
        opened
            .filter(|(q, _)| dist(*q, e2) <= 1e-6)
            .map_or_else(|| eng.p.entry_top(), |(_, pz)| pz)
    };
    let pre = arc_pre_steps(lane_top, z_top, eng.p.stepdown);
    let mut pairs = Vec::with_capacity(pre.len() + 1);
    let mut cur = lane_top;
    for next in pre {
        pairs.push((cur, next));
        cur = next;
    }
    pairs.push((z_top, z));
    let mut arcs = Vec::with_capacity(pairs.len());
    for &(top, bot) in &pairs {
        arcs.push(wall_arc_fit(eng, e2, bot, top, first)?);
    }
    for ((top, _), arc) in pairs.into_iter().zip(arcs) {
        wall_arc_push(b, eng, top, hop_z, &arc);
    }
    *opened = Some((e2, z));
    Ok(())
}

/// #8267: bore-side `Entry3D::Arc` fit-and-push with optional pre-stepping
/// when an upper level entered by a different arm and left the arc lane uncut.
#[allow(clippy::too_many_arguments)]
pub(super) fn bore_arc_entry(
    b: &mut PathBuilder,
    p: &ContourParams,
    center: &Region,
    e2: Point2,
    z: f64,
    prev_z: f64,
    tz: f64,
    zf: f64,
    mat_top: f64,
    first_entry: bool,
    arc_top: Option<f64>,
    first: Option<&Seg>,
) -> Result<Point2, &'static str> {
    let a = &p.links.approach;
    let dir = first.and_then(|s| seg_dir(e2, s)).ok_or("the first cut has no direction to be tangent to")?;
    let ok = |s, q| super::slots::chord_clears(center, s, q);
    let r = a.arc_nominal(p.tool_diameter);
    let l = arc_lead_swept(e2, dir, zf, z, r, a.arc_sweep_rad(), p.tolerance, ok)?;
    let mut mids = Vec::new();
    if !first_entry && prev_z < mat_top - 1e-6
        && let Some(lane_top) = arc_top
    {
        for z_mid in arc_pre_steps(lane_top, prev_z, p.stepdown) {
            mids.push(arc_lead_swept(e2, dir, zf, z_mid, l.radius, a.arc_sweep_rad(), p.tolerance, ok)?);
        }
    }
    let (fd, pf) = (a.descent_feed(p.feed), a.plunge(p.plunge_feed));
    for mid in &mids {
        if mid.top < zf {
            super::contour_link::guard(b, p, mid.start, mid.top, mat_top, "the arc entry's axial drop");
        }
        push_arc_lead(b, mid, tz, zf, fd, pf);
        let at = b.at();
        b.push(MoveKind::Rapid, Point3::new(at.x, at.y, tz), None);
    }
    if l.top < zf {
        super::contour_link::guard(b, p, l.start, l.top, mat_top, "the arc entry's axial drop");
    }
    push_arc_lead(b, &l, tz, zf, fd, pf);
    Ok(l.start)
}

/// One window's leads, `plan_leads`' answer - unless the window is a
/// whole closed ring whose tangential lead-in and lead-out cross each
/// other at the seam. A seam on a corner or a tessellation vertex has
/// two tangents (the walk's end and its start differ by the turn), so
/// the two half arcs - one tangent to each - meet a second time out in
/// the air: the verifier's crossing, and the "loop" a viewer sees. The
/// lead-out is then re-solved as the arc tangent to the walk's END
/// tangent at the seam (G1, as before) that ends exactly where the
/// lead-in starts: two circles through the same two points cross
/// nowhere else, so the pair closes into one clean figure and the next
/// level leaves from the point this one entered at. The room law
/// (`lead_fit`) must still hold it, or the planned pair stands and the
/// note says the crossing remains.
pub(super) fn seam_leads(
    walk: &[Seg],
    poly: &[Point2],
    p: &ContourParams,
    legal: &Legal,
    notes: &mut Vec<String>,
) -> (Point2, Vec<Seg>, Vec<Seg>) {
    let mut said = Vec::new();
    let planned = plan_leads(walk, poly, p, legal, &mut said);
    for n in said {
        say(notes, n);
    }
    let n = poly.len();
    let closed = n > 2 && dist(poly[0], poly[n - 1]) <= 1e-9;
    let tangential =
        matches!(p.lead, Lead::Tangential { .. }) && matches!(p.lead_out_shape(), Lead::Tangential { .. });
    if !(closed && tangential && crosses(planned.0, &planned.1, poly[0], &planned.2)) {
        return planned;
    }
    let s = poly[0];
    let e = planned.0;
    let t1 = walk_tangent(walk, poly, false);
    let n1 = air_side(t1, p.climb);
    let ccw = match planned.2.first() {
        Some(Seg::Arc { ccw, .. }) => Some(*ccw),
        _ => None,
    };
    // The circle through s with its center on s's air normal n1 that
    // also passes through e: |rho n1 - (e - s)| = rho.
    let (dx, dy) = (e.x - s.x, e.y - s.y);
    let along = dx * n1.x + dy * n1.y;
    let rho = (dx * dx + dy * dy) / (2.0 * along);
    let out = match ccw {
        Some(ccw) if along > 0.0 && rho.is_finite() && rho > 0.0 => {
            let c = Point2::new(s.x + n1.x * rho, s.y + n1.y * rho);
            vec![Seg::Arc { center: c, ccw, to: e }]
        }
        _ => Vec::new(),
    };
    if !out.is_empty() && segs_hold(legal, s, &out, slack(p)) && !crosses(e, &planned.1, s, &out) {
        say(
            notes,
            format!(
                "lead: the lead-in and lead-out crossed at the ring seam ({:.3}, {:.3}) - the \
                 lead-out now closes on the lead-in's start",
                s.x, s.y
            ),
        );
        return (planned.0, planned.1, out);
    }
    say(
        notes,
        format!(
            "lead: the lead-in and lead-out cross at the ring seam ({:.3}, {:.3}) and no \
             closing lead-out holds the room - kept as planned",
            s.x, s.y
        ),
    );
    planned
}

/// Push `n` unless it was already said.
pub(super) fn say(notes: &mut Vec<String>, n: String) {
    if !notes.contains(&n) {
        notes.push(n);
    }
}

/// Bound on samples per flattened piece.
const MAX_SAMPLES: usize = 4096;
/// Flattening step for the crossing test (mm).
const STEP: f64 = 0.05;

/// `segs` walked from `from`, flattened to a polyline.
pub(super) fn flatten(from: Point2, segs: &[Seg]) -> Vec<Point2> {
    let mut out = vec![from];
    let mut at = from;
    for seg in segs {
        match seg {
            Seg::Line(qs) => {
                out.extend(qs.iter().copied());
                if let Some(&q) = qs.last() {
                    at = q;
                }
            }
            Seg::Arc { center: c, ccw, to } => {
                let rad = dist(at, *c);
                let a0 = (at.y - c.y).atan2(at.x - c.x);
                let a1 = (to.y - c.y).atan2(to.x - c.x);
                let sweep = if *ccw { a1 - a0 } else { a0 - a1 }.rem_euclid(TAU);
                if rad.is_finite() && sweep.is_finite() {
                    let k = ((sweep * rad / STEP).ceil() as usize).clamp(8, MAX_SAMPLES);
                    let dir = if *ccw { 1.0 } else { -1.0 };
                    for i in 1..k {
                        let a = a0 + dir * sweep * i as f64 / k as f64;
                        out.push(Point2::new(c.x + rad * a.cos(), c.y + rad * a.sin()));
                    }
                }
                out.push(*to);
                at = *to;
            }
        }
    }
    out
}

fn orient(a: Point2, b: Point2, c: Point2) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Do the lead-in (walked from `a0`) and the lead-out (from `b0`)
/// properly cross? Pieces touching at a shared point - the seam, or the
/// far end of one closed circle - are contact, not crossing.
pub(super) fn crosses(a0: Point2, a: &[Seg], b0: Point2, b: &[Seg]) -> bool {
    let (pa, pb) = (flatten(a0, a), flatten(b0, b));
    pa.windows(2).any(|s| pb.windows(2).any(|t| chords_cross(s[0], s[1], t[0], t[1])))
}

/// Do chords `s0-s1` and `t0-t1` properly cross? Chords touching at a
/// shared end (within 0.1 nm) are contact, not crossing.
pub(super) fn chords_cross(s0: Point2, s1: Point2, t0: Point2, t1: Point2) -> bool {
    let near = |u: Point2, v: Point2| dist(u, v) <= 1e-7;
    if near(s0, t0) || near(s0, t1) || near(s1, t0) || near(s1, t1) {
        return false;
    }
    let (d1, d2) = (orient(s0, s1, t0), orient(s0, s1, t1));
    let (d3, d4) = (orient(t0, t1, s0), orient(t0, t1, s1));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}
