//! The planned rapids of all operations as one ordered chain, the forward-only on-plan test of a read rapid (direction included), and the XY clearance of a segment from a stock rectangle.
//! Provenance: clean-room, CamCraft's own read-back contract (plan of #5761); point-to-segment and segment-to-segment distance from computational geometry.

use super::flatten::seg_dist;
use super::plan::{ExpectedPlan, PlanKind};
use super::space::{window_end, Ctx};

/// One planned rapid, in the work frame.
#[derive(Clone, Copy, Debug)]
struct Seg {
    op: usize,
    mi: usize,
    from: [f64; 3],
    to: [f64; 3],
}

/// A place on the chain: the rapid, then the fraction along it.
pub(crate) type RapidAt = (usize, f64);

/// The planned rapids of every operation, in plan order.
pub(crate) struct RapidPath {
    segs: Vec<Seg>,
}

impl RapidPath {
    pub fn new(plan: &ExpectedPlan) -> Self {
        let mut segs = Vec::new();
        for (op, p) in plan.ops.iter().enumerate() {
            let mut from = p.start;
            for (mi, m) in p.moves.iter().enumerate() {
                if m.kind == PlanKind::Rapid {
                    segs.push(Seg { op, mi, from, to: m.to });
                }
                from = m.to;
            }
        }
        RapidPath { segs }
    }

    /// The place of the first planned rapid after cut `mi` of op `op`, when it is ahead of `at`.
    pub fn after_cut(&self, op: usize, mi: usize, at: RapidAt) -> RapidAt {
        let j = self.segs.partition_point(|s| (s.op, s.mi) < (op, mi));
        if j > at.0 { (j, 0.0) } else { at }
    }

    /// Every point of `pts`, in travel order, lies on a planned rapid of the window ahead of `at`,
    /// and never behind the point before it: a rapid that runs a planned leg backwards is not on
    /// the plan. On success `at` moves to the place of the last point.
    pub fn on_plan(&self, ctx: &mut Ctx<'_>, at: &mut RapidAt, pts: &[[f64; 3]]) -> bool {
        let mut local = *at;
        for p in pts {
            match self.find(ctx, local, *p) {
                Some(next) => local = next,
                None => return false,
            }
        }
        *at = local;
        true
    }

    fn find(&self, ctx: &mut Ctx<'_>, at: RapidAt, p: [f64; 3]) -> Option<RapidAt> {
        let n = self.segs.len();
        if at.0 >= n {
            return None;
        }
        (at.0..=window_end(at.0, n)).find_map(|j| {
            let s = self.segs.get(j)?;
            ctx.work = ctx.work.saturating_add(1);
            if seg_dist(p, s.from, s.to) > ctx.tol {
                return None;
            }
            let (t, len) = along(p, s.from, s.to);
            let back = if len > 0.0 { ctx.tol / len } else { f64::INFINITY };
            (j > at.0 || t >= at.1 - back).then_some((j, t))
        })
    }
}

/// The fraction of `p` along `a`..`b` (clamped to 0..=1) and the length of the segment.
fn along(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> (f64, f64) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if !(len2 > 0.0 && len2.is_finite()) {
        return (0.0, 0.0);
    }
    let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1] + (p[2] - a[2]) * d[2]) / len2;
    (t.clamp(0.0, 1.0), len2.sqrt())
}

/// The XY distance of the segment `a`..`b` from the rectangle `min`..`max` (0 when they touch).
pub(crate) fn seg_rect_dist_xy(a: [f64; 3], b: [f64; 3], min: [f64; 3], max: [f64; 3]) -> f64 {
    let inside = |p: [f64; 3]| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1];
    if inside(a) || inside(b) {
        return 0.0;
    }
    let c = [[min[0], min[1]], [max[0], min[1]], [max[0], max[1]], [min[0], max[1]]];
    (0..4)
        .map(|i| {
            let (p, q) = (c[i], c[(i + 1) % 4]);
            seg_seg_dist_xy([a[0], a[1]], [b[0], b[1]], p, q)
        })
        .fold(f64::INFINITY, f64::min)
}

fn seg_seg_dist_xy(a: [f64; 2], b: [f64; 2], p: [f64; 2], q: [f64; 2]) -> f64 {
    let cross = |o: [f64; 2], u: [f64; 2], v: [f64; 2]| (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]);
    let (d1, d2) = (cross(p, q, a), cross(p, q, b));
    let (d3, d4) = (cross(a, b, p), cross(a, b, q));
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0)) {
        return 0.0;
    }
    let z = |v: [f64; 2]| [v[0], v[1], 0.0];
    seg_dist(z(a), z(p), z(q)).min(seg_dist(z(b), z(p), z(q))).min(seg_dist(z(p), z(a), z(b))).min(seg_dist(z(q), z(a), z(b)))
}
