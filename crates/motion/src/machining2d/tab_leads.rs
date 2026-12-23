//! #8369: the leads of a tabbed level stay out of the stock that the whole
//! levels above left. Provenance: our own rule from the axial depth of cut
//! (one stepdown for each level, plane geometry); no vendor material.

use std::collections::HashMap;

use crate::geo2d::Point2;

use super::contour_entry::say;
use super::ring::dist;
use super::tab_bridge::{KeepCut, SLACK, ride_leads};

/// The notes of the leads that a tabbed level drops (#8369).
pub const TAB_LEAD_OUT: &str = "tabs: the tabbed levels have no lead-out - it starts beside a tab, where the levels above left the stock at its full height; the tool lifts off the wall there";
pub const TAB_LEAD_IN: &str = "tabs: the tabbed levels have no lead-in - it stands where the levels above left the stock at its full height; the tool goes down on the ring that they cut";

/// #8369: where the whole levels of each ring start. A lead cuts one
/// stepdown only where each level above cut it too. The whole levels leave
/// the ring at its seam and a tabbed level leaves it beside a tab, so under
/// whole levels its lead-out would run through stock of their full height.
/// So would its lead-in, where they start at another point (a ring that
/// shares its levels keeps its seam, `tab_clear::level_start`). Such a lead
/// is dropped with a note: the tool goes down and lifts on the ring, which
/// each level above cut. A level that the tool reaches by staying down cuts
/// no lead-in ([`WholeStarts::stayed`]), so the levels below it have none.
#[derive(Default)]
pub(super) struct WholeStarts(HashMap<usize, Point2>);

impl WholeStarts {
    /// The level of ring `li` was reached by staying down: it starts at the
    /// noted point, but it cut no lead-in there. Forget the point.
    pub(super) fn stayed(&mut self, li: usize) {
        self.0.remove(&li);
    }

    /// The leads of keep `k` of `n` of ring `li`: a whole level (`!tabbed`)
    /// keeps them and its start is noted; a tabbed level keeps those that
    /// its ride and the levels above allow (`first_tabbed`: no level of the
    /// ring is whole).
    pub(super) fn leads(&mut self, li: usize, c: KeepCut, (k, n): (usize, usize), (tabbed, first_tabbed): (bool, bool), notes: &mut Vec<String>) -> KeepCut {
        let (poly, walk, mut entry, mut lead, mut lead_off) = ride_leads(c, k, n);
        let start = poly.first().copied();
        if !tabbed {
            if let Some(q) = start {
                self.0.insert(li, q);
            }
        } else if !first_tabbed {
            let same = start.zip(self.0.get(&li)).is_some_and(|(a, b)| dist(a, *b) <= SLACK);
            if !lead.is_empty() && !same {
                lead.clear();
                entry = start.unwrap_or(entry);
                say(notes, TAB_LEAD_IN.into());
            }
            if !lead_off.is_empty() {
                lead_off.clear();
                say(notes, TAB_LEAD_OUT.into());
            }
        }
        (poly, walk, entry, lead, lead_off)
    }
}
