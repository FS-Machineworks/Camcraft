//! Provenance: our own design (#5680) - a vertical rapid beside a wall that an earlier operation left stock on, read from the shop rule "never rapid through stock"; plain geometry of a triangle and a vertical cylinder, no vendor material consulted.
//!
//! The setup's earlier operations leave `prior_leave` of stock on every
//! wall they finished. A later operation that keeps less (`own_leave`)
//! rides those walls closer: its cutter's edge stands inside that skin.
//! Where such an operation starts below the top of the wall (its Top,
//! `floor_z`), the skin above its Top is still there, and a vertical
//! rapid at the wall runs the cutter up or down through it. The rest
//! grid cannot see a skin this thin (its cell is an eighth of the
//! smallest radius ahead), so the law reads the part itself: the skin is
//! within `prior_leave` of the part, so the cutter meets it exactly where
//! part material stands within `radius + prior_leave` of its axis.

use super::types::Warning;

use crate::cl::{MoveKind, Toolpath};
use crate::geometry::{Point3, Triangle};

/// Below this the two leaves are the same number: no skin is left.
pub const LEAVE_TOL: f64 = 1e-3;

/// The skin law of one operation: its cutter's radius, the largest leave
/// of the operations ahead, its own leave and its Top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeaveLaw {
    pub radius: f64,
    pub prior_leave: f64,
    pub own_leave: f64,
    pub floor_z: f64,
}

impl LeaveLaw {
    /// `Some` only when an earlier operation left more than this one keeps
    /// and every number is a number: with no thicker skin ahead there is
    /// nothing to read, and the path is what it was.
    #[must_use]
    pub fn of(radius: f64, prior_leave: f64, own_leave: f64, floor_z: f64) -> Option<Self> {
        let own = if own_leave.is_finite() { own_leave.max(0.0) } else { 0.0 };
        (radius.is_finite() && radius > 0.0 && prior_leave.is_finite() && floor_z.is_finite() && prior_leave > own + LEAVE_TOL)
            .then_some(Self { radius, prior_leave, own_leave: own, floor_z })
    }

    /// The top of the skin a vertical rapid at (`x`, `y`) between `lo`
    /// and `hi` runs through: `Some(part top + prior_leave)` when part
    /// material within `radius + prior_leave` of the axis stands above
    /// the rapid's lower end (and above the operation's Top) - the skin
    /// on it is then in the cutter's way. `None` is a clear rapid.
    #[must_use]
    pub fn skin_top(&self, facets: &[Triangle], x: f64, y: f64, lo: f64, hi: f64) -> Option<f64> {
        if !(x.is_finite() && y.is_finite() && lo.is_finite() && hi.is_finite() && hi > lo) {
            return None;
        }
        let rho = self.radius + self.prior_leave - LEAVE_TOL;
        let top = part_top_in_disc(facets, x, y, rho)? + self.prior_leave;
        (top > lo.max(self.floor_z) + LEAVE_TOL).then_some(top)
    }
}

/// The highest part point within `rho` of the vertical line through
/// (`x`, `y`): the maximum of z over every facet cut by that cylinder.
#[must_use]
pub fn part_top_in_disc(facets: &[Triangle], x: f64, y: f64, rho: f64) -> Option<f64> {
    if !(rho.is_finite() && rho > 0.0) {
        return None;
    }
    let mut best: Option<f64> = None;
    for t in facets {
        let (x0, x1) = (t.a.x.min(t.b.x).min(t.c.x), t.a.x.max(t.b.x).max(t.c.x));
        let (y0, y1) = (t.a.y.min(t.b.y).min(t.c.y), t.a.y.max(t.b.y).max(t.c.y));
        if x0 > x + rho || x1 < x - rho || y0 > y + rho || y1 < y - rho {
            continue;
        }
        if let Some(z) = facet_top_in_disc(t, x, y, rho)
            && z.is_finite()
        {
            best = Some(best.map_or(z, |b| b.max(z)));
        }
    }
    best
}

/// The maximum of z over the part of `t` within `rho` of the line. z is
/// linear on the facet, so the maximum lies on the boundary of the cut
/// region: a vertex inside, an end of an edge's inside stretch, or (on a
/// facet that is not vertical) the circle's point up the facet's slope,
/// or its centre on a level facet.
fn facet_top_in_disc(t: &Triangle, x: f64, y: f64, rho: f64) -> Option<f64> {
    let r2 = rho * rho;
    let inside = |p: Point3| (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y) <= r2;
    let mut best: Option<f64> = None;
    let mut keep = |z: f64| best = Some(best.map_or(z, |b: f64| b.max(z)));
    for v in [t.a, t.b, t.c] {
        if inside(v) {
            keep(v.z);
        }
    }
    for (p, q) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
        if let Some((s0, s1)) = edge_inside(p, q, x, y, r2) {
            keep(p.z + (q.z - p.z) * s0);
            keep(p.z + (q.z - p.z) * s1);
        }
    }
    // The facet's plane: n . (P - a) = 0, so z = a.z - (nx (x - a.x) + ny (y - a.y)) / nz.
    let (u, w) = (t.b - t.a, t.c - t.a);
    let n = Point3::new(u.y * w.z - u.z * w.y, u.z * w.x - u.x * w.z, u.x * w.y - u.y * w.x);
    let nn = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
    if nn > 0.0 && n.z.abs() > 1e-9 * nn {
        let z_at = |px: f64, py: f64| t.a.z - (n.x * (px - t.a.x) + n.y * (py - t.a.y)) / n.z;
        let (gx, gy) = (-n.x / n.z, -n.y / n.z);
        let g = gx.hypot(gy);
        let mut probe = |px: f64, py: f64| {
            if in_projection(t, px, py) {
                keep(z_at(px, py));
            }
        };
        probe(x, y);
        if g > 0.0 && g.is_finite() {
            probe(x + rho * gx / g, y + rho * gy / g);
        }
    }
    best
}

/// The stretch `[s0, s1]` of edge `p`..`q` (as fractions of its length)
/// whose XY lies within the circle, or `None`.
fn edge_inside(p: Point3, q: Point3, x: f64, y: f64, r2: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let (fx, fy) = (p.x - x, p.y - y);
    let a = dx * dx + dy * dy;
    let c = fx * fx + fy * fy - r2;
    if a <= 0.0 {
        // A vertical edge: all of it or none of it.
        return (c <= 0.0).then_some((0.0, 1.0));
    }
    let b = 2.0 * (fx * dx + fy * dy);
    let disc = b * b - 4.0 * a * c;
    if disc.is_nan() || disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let (s0, s1) = ((-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a));
    let (s0, s1) = (s0.max(0.0), s1.min(1.0));
    (s0 <= s1).then_some((s0, s1))
}

/// Whether (`px`, `py`) lies in the XY projection of `t` (edges included).
fn in_projection(t: &Triangle, px: f64, py: f64) -> bool {
    let side = |a: Point3, b: Point3| (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x);
    let (d0, d1, d2) = (side(t.a, t.b), side(t.b, t.c), side(t.c, t.a));
    let neg = d0 < 0.0 || d1 < 0.0 || d2 < 0.0;
    let pos = d0 > 0.0 || d1 > 0.0 || d2 > 0.0;
    !(neg && pos)
}

/// Law (d) for the skin (#5680): every vertical rapid of `path` that runs
/// through the stock an earlier operation left on a wall is convicted as
/// [`Warning::RapidInStock`] - up or down, the cutter's edge drags through
/// that metal at rapid. A rapid already convicted keeps its one warning.
pub fn convict_rapids_through_leave(path: &Toolpath, facets: &[Triangle], law: &LeaveLaw, z_tol: f64, warns: &mut Vec<Warning>) {
    for (at, m) in path.moves.iter().enumerate() {
        if m.kind != MoveKind::Rapid || m.arc.is_some() {
            continue;
        }
        let (dx, dy) = (m.to.x - m.from.x, m.to.y - m.from.y);
        if dx * dx + dy * dy > z_tol * z_tol || (m.to.z - m.from.z).abs() <= z_tol {
            continue;
        }
        let (lo, hi) = (m.from.z.min(m.to.z), m.from.z.max(m.to.z));
        let w = Warning::RapidInStock { at };
        if law.skin_top(facets, m.from.x, m.from.y, lo, hi).is_some() && !warns.contains(&w) {
            warns.push(w);
        }
    }
}

#[cfg(test)]
#[path = "prior_leave_tests.rs"]
mod prior_leave_tests;
