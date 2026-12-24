//! #8471: with tabs, "Blend turns" rounds the corners of a contour ring one
//! time, before any level is cut. Provenance: our own rule from the axial
//! depth of cut (each level follows the path of the level above it); the
//! arcs are those of `fillet`, plane geometry; no vendor material.
//!
//! A level that rounds a corner leaves stock in it. Each cut of a tabbed
//! level starts and ends at a tab, and the ride over a tab follows the ring,
//! so rounding each cut by itself left some corners sharp: the tool then went
//! through the stock that all the levels above left there. One rounded ring
//! for the levels, the rides and the tab windows has no such corner.

use crate::geo2d::Point2;

use super::arcs::fit_arcs_sided;
use super::contour_entry::flatten;
use super::contour_params::ContourParams;
use super::contour_start::start_at;
use super::fillet::{Legal, fillet_corners};
use super::fillet_tally::{FilletTally, corner_arc_radius};
use super::ring::dist;

/// Whether the ring is rounded here, and so not cut by cut.
pub(super) fn whole_ring(p: &ContourParams) -> bool {
    p.blend_turns && p.tab_count > 0
}

/// Whether each cut rounds its own corners.
pub(super) fn each_cut(p: &ContourParams) -> bool {
    p.blend_turns && !whole_ring(p)
}

/// The closed ring `pts` with its corners rounded where [`whole_ring`]
/// holds, else as it is; and what the rounding did. The walk that is rounded
/// starts in the middle of the longest edge, so that no corner is its seam;
/// the ring that comes back starts nearest to the start of `pts`. A corner
/// that `fillet` refuses stays sharp on each level.
pub(super) fn ring(pts: Vec<Point2>, p: &ContourParams, legal: &Legal) -> (Vec<Point2>, FilletTally) {
    let n = pts.len();
    if !whole_ring(p) || n < 3 {
        return (pts, FilletTally::default());
    }
    let edge = |i: usize| (pts[i], pts[(i + 1) % n]);
    let len = |i: &usize| {
        let (a, b) = edge(*i);
        dist(a, b)
    };
    let Some(i) = (0..n).max_by(|a, b| len(a).total_cmp(&len(b))) else {
        return (pts, FilletTally::default());
    };
    let (a, b) = edge(i);
    let mut open = start_at(&pts, Point2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5));
    open.push(open[0]);
    // A radius that the door of the operation refuses rounds nothing.
    let rho = corner_arc_radius(p.blend_radius, p.tool_diameter).unwrap_or(0.0);
    let walk = fit_arcs_sided(&open, p.tolerance, legal.air_left);
    let (round, tally) = fillet_corners(&walk, open[0], rho, p.tolerance, legal);
    if tally.rounded == 0 {
        return (pts, tally);
    }
    let mut out = flatten(open[0], &round);
    out.pop();
    (start_at(&out, pts[0]), tally)
}
