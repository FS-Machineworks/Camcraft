//! The deep-hole pecking group's door at command creation (#4095): the group
//! belongs to the Deep cycle, its numbers must make a chain, and its
//! deepened start must be above each hole's bottom. Anything else is
//! refused by name when a command is made, not deep in a post.
//!
//! Provenance: our own validate-early law (AGENTS.md Prime Directive); the
//! behaviour is the deep-hole peck of the published HEIDENHAIN manuals
//! 533 190-22 (pp. 346-348) and 1303406-22 (pp. 95-101), read for
//! behaviour only.

use crate::drilling::CycleChoice;
use crate::operation::types::params::OpParams;

impl OpParams {
    /// The by-name refusal of a Drill operation whose deep-hole pecking
    /// group is on and cannot be used, or `None`. The commands ask it. A
    /// hole's own bottom may be unknown here (holes may be empty, or the
    /// depth may come from a stated plane): the generator refuses that
    /// hole by name.
    #[must_use]
    pub fn deep_peck_refusal(&self) -> Option<String> {
        let OpParams::Drill { cycle, peck, dwell, holes, cross, bottom_z, deep_peck: Some(dp), .. } = self else {
            return None;
        };
        if *cycle != CycleChoice::Deep {
            return Some("deep-hole pecking needs cycle Deep: turn deep-hole pecking off before changing the cycle".into());
        }
        if !cross.is_empty() {
            return Some("deep-hole pecking is for the mill's Z holes, not for radial (cross) holes".into());
        }
        if *dwell > 0.0 {
            return Some(
                "deep-hole pecking cannot dwell at the bottom yet: the hole is posted as plain moves, which carry no dwell - set the dwell to 0"
                    .into(),
            );
        }
        if let Some(why) = dp.refusal(*peck) {
            return Some(why);
        }
        if bottom_z.is_none()
            && dp.start_depth > 0.0
            && let Some((i, h)) = holes.iter().enumerate().find(|(_, h)| dp.start_depth >= h.entry_z - h.floor_z)
        {
            return Some(format!(
                "deep-hole pecking: hole {} at ({}, {}): the deepened start {} is not above the hole bottom ({} deep)",
                i + 1,
                h.xy.x,
                h.xy.y,
                dp.start_depth,
                h.entry_z - h.floor_z
            ));
        }
        None
    }
}
