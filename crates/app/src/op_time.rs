//! The estimated time of one operation (#6108): the tool list's own law
//! (`tool_list::tally`, handbook time = distance / rate) applied to one
//! operation's cached path. Provenance: our own design; no vendor material.
//!
//! - **One law.** [`cached`] is the tally the tool list adds into its
//!   rows, so a tool row is the sum of its operations plus the per-load
//!   tool-change allowance ([`crate::tool_list::TOOL_CHANGE_S`]), which
//!   belongs to a load of the tool, not to any one operation.
//! - **No time, not zero.** [`estimate`] answers only for a current
//!   operation: a cached path, status Ok and no tool-gate problem. A
//!   never-generated, stale, failed or blocked operation has none.
//! - **Reader only.** Nothing here writes the world.

use flecs_ecs::prelude::{Entity, World};
use serde_json::{json, Value};

use crate::model;
use crate::operation::{self, OpStatus};

/// One operation's estimate: travel in mm, time in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpTime {
    /// Cutting travel (feed and plunge moves), mm.
    pub cut_mm: f64,
    /// Rapid travel, mm.
    pub rapid_mm: f64,
    /// Cutting time (feed and plunge moves, cycle dwells), seconds.
    pub cut_s: f64,
    /// Rapid time (air), seconds.
    pub rapid_s: f64,
}

impl OpTime {
    /// The operation's whole estimate, seconds; never NaN or infinite.
    #[must_use]
    pub fn secs(&self) -> f64 {
        finite(self.cut_s + self.rapid_s)
    }
}

/// The tally of the operation's cached path, whatever its freshness
/// (the tool list's law: a stale cached path still counts in its row).
#[must_use]
pub fn cached(world: &World, e: &Entity) -> Option<OpTime> {
    model::with_toolpath(world, e, |tp| {
        let (cut_mm, rapid_mm, cut_s, rapid_s) = crate::tool_list::tally(&tp.path.moves, &tp.path.cycles);
        OpTime { cut_mm: finite(cut_mm), rapid_mm: finite(rapid_mm), cut_s: finite(cut_s), rapid_s: finite(rapid_s) }
    })
}

/// The estimate a person or an agent is shown: only for a current
/// operation; `None` (not zero) otherwise.
#[must_use]
pub fn estimate(world: &World, e: &Entity) -> Option<OpTime> {
    if operation::status_of(world, e) != OpStatus::Ok || operation::tool_gate::tool_problem_of(world, e).is_some() {
        return None;
    }
    cached(world, e)
}

/// Seconds as a clock: "0:48", "12:05", "1:02:03"; "n/a" for a value
/// that is not a finite non-negative number of seconds.
#[must_use]
pub fn clock(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 || secs >= 1.0e12 {
        return "n/a".to_owned();
    }
    // In range by the guard above: a whole count of seconds.
    let total = secs.round() as u64;
    let (h, m, s) = (total / 3600, (total / 60) % 60, total % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// An MCP operation row with the estimate added (#6108): `est_s`,
/// `est_cut_s` and `est_rapid_s` in seconds, or no key at all for an
/// operation that is not current.
pub(crate) fn with_json(mut v: Value, world: &World, e: &Entity) -> Value {
    if let Some(t) = estimate(world, e) {
        v["est_s"] = json!(t.secs());
        v["est_cut_s"] = json!(t.cut_s);
        v["est_rapid_s"] = json!(t.rapid_s);
    }
    v
}

/// A sum that would overflow reads as the largest finite double.
fn finite(v: f64) -> f64 {
    if v.is_finite() { v } else { f64::MAX }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn clock_reads_minutes_and_hours() {
        assert_eq!(clock(48.0), "0:48");
        assert_eq!(clock(725.4), "12:05");
        assert_eq!(clock(3723.0), "1:02:03");
        assert_eq!(clock(f64::NAN), "n/a");
        assert_eq!(clock(-1.0), "n/a");
    }
}
