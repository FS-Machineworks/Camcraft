//! Names the program ops whose cached moves reach a program-gouge cell (#6545).
//! Provenance: our own design - a point-to-segment distance test of each op's
//! tool atom against the cell the program sim convicts; nothing from vendor
//! material.
//!
//! The program sim judges the whole program as one stock, so its refusal
//! carries a position and a depth but no operation. This reads the same
//! plan the sim walked ([`crate::stock_sim::plan_program`]) and lists, in
//! program order, each op that has a feed or plunge move within the tool
//! radius of the cell's XY with its tip at or below the cell's sim height.
//! It only ADDS words to a refusal that already blocks: it never decides
//! whether the program is safe. A program that spans setups held
//! differently is read in a frame the cached moves are not in, so it is
//! left unnamed rather than named wrongly.

use crate::cl::{Move, MoveKind};
use crate::geometry::Point3;

/// Slack for the tip test and the radius test, mm (a micron lattice).
const EPS: f64 = 1e-4;

/// The distance from `(x, y)` to the XY segment `a..b`.
fn seg_dist(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
}

/// Points along the move's XY path: its ends, and for an arc 32 samples.
fn path_points(m: &Move) -> Vec<(f64, f64)> {
    let (a, b) = ((m.from.x, m.from.y), (m.to.x, m.to.y));
    let Some(arc) = m.arc else { return vec![a, b] };
    let (c, r0) = ((arc.center.x, arc.center.y), (a.0 - arc.center.x).hypot(a.1 - arc.center.y));
    let a0 = (a.1 - c.1).atan2(a.0 - c.0);
    let mut sweep = (b.1 - c.1).atan2(b.0 - c.0) - a0;
    if arc.ccw && sweep <= 0.0 {
        sweep += std::f64::consts::TAU;
    }
    if !arc.ccw && sweep >= 0.0 {
        sweep -= std::f64::consts::TAU;
    }
    (0..=32).map(|i| a0 + sweep * f64::from(i) / 32.0).map(|t| (c.0 + r0 * t.cos(), c.1 + r0 * t.sin())).collect()
}

/// Whether `moves`, swept by a tool of `radius`, reach the cell `at`.
fn reaches(moves: &[Move], radius: f64, at: Point3) -> bool {
    if !(radius.is_finite() && at.x.is_finite() && at.y.is_finite() && at.z.is_finite()) {
        return false;
    }
    moves.iter().filter(|m| m.kind != MoveKind::Rapid).any(|m| {
        if m.from.z.min(m.to.z) > at.z + EPS {
            return false;
        }
        let pts = path_points(m);
        pts.windows(2).any(|w| seg_dist(w[0], w[1], (at.x, at.y)) <= radius + EPS)
    })
}

/// ` - cut by <ops>` for the ops that reach `at`, `None` when none does or
/// the program is not read in one frame.
pub(super) fn gouge_ops(world: &flecs_ecs::prelude::World, at: Option<Point3>) -> Option<String> {
    let at = at?;
    let planned = crate::stock_sim::plan_program(world).ok()?;
    let first = planned.first()?;
    if planned.iter().any(|p| p.setup != first.setup) {
        return None;
    }
    let names: Vec<&str> = planned.iter().filter(|p| reaches(&p.moves, p.radius, at)).map(|p| p.name.as_str()).collect();
    (!names.is_empty()).then(|| format!("cut by {}", names.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(from: (f64, f64, f64), to: (f64, f64, f64)) -> Move {
        Move::new(MoveKind::Feed, Point3::new(from.0, from.1, from.2), Point3::new(to.0, to.1, to.2), Some(100.0))
    }

    #[test]
    fn a_plunge_reaches_a_cell_within_the_radius_and_below_its_height() {
        let m = [feed((0.0, 0.0, 10.0), (0.0, 0.0, -1.0))];
        let at = Point3::new(2.0, 0.0, -1.0);
        assert!(reaches(&m, 2.75, at), "inside the radius, tip at the cell");
        assert!(!reaches(&m, 1.9, at), "outside the radius");
        assert!(!reaches(&m, 2.75, Point3::new(2.0, 0.0, -2.0)), "the tip stopped above the cell");
        let rapid = [Move::new(MoveKind::Rapid, Point3::new(0.0, 0.0, 10.0), Point3::new(0.0, 0.0, -1.0), None)];
        assert!(!reaches(&rapid, 2.75, at), "a rapid cuts nothing");
        assert!(!reaches(&m, f64::NAN, at), "a non-finite radius reaches nothing");
    }
}
