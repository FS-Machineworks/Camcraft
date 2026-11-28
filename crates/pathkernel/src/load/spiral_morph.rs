//! The morph of the Offset rings spiral (#3933): one revolution that leaves
//! one level ring at its seam and arrives on the seam of the next ring out,
//! and the check that the revolution stays in the band between the two
//! rings (so that it stays in the cutter-centre area).
//! Provenance: the spiral from consecutive offsets, each revolution a blend
//! of one offset into the next by arc length (Held & Spielberger 2009, "A
//! smooth spiral tool path for high speed machining of 2D pocket-shaped
//! objects", Computer-Aided Design 41(7)), with the nearest-point
//! correspondence between neighbouring rings (our simplification, as in the
//! HSM planner of `camcraft-motion`); the proper-crossing test of two
//! segments by orientation signs (any computational geometry text, e.g. de
//! Berg et al., "Computational Geometry", ch. 2). No vendor material
//! consulted.

use std::collections::HashMap;

use crate::Point2;

fn dist(a: Point2, b: Point2) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// The ring `pts` (open, closing edge implied) with each edge longer than
/// `most` split evenly; its points and their order kept.
pub(super) fn densify(pts: &[Point2], most: f64) -> Vec<Point2> {
    let n = pts.len();
    if n < 2 || !(most.is_finite() && most > 0.0) {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        out.push(a);
        let parts = (dist(a, b) / most).ceil().clamp(1.0, 1e5) as usize;
        for j in 1..parts {
            let t = j as f64 / parts as f64;
            out.push(Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t));
        }
    }
    out
}

/// The ring `pts` (open) walked closed from index `k`: `n + 1` points, the
/// first repeated last.
pub(super) fn lap_from(pts: &[Point2], k: usize) -> Vec<Point2> {
    let n = pts.len();
    if n == 0 {
        return Vec::new();
    }
    (0..=n).map(|j| pts[(k + j) % n]).collect()
}

/// The vertex of `pts` nearest `p` (the first one on a tie).
pub(super) fn nearest(pts: &[Point2], p: Point2) -> usize {
    (0..pts.len()).min_by(|&i, &j| dist(pts[i], p).total_cmp(&dist(pts[j], p))).unwrap_or(0)
}

/// Nearest point on the polyline `b` to `p`.
fn project(b: &[Point2], p: Point2) -> Point2 {
    let mut best = (f64::INFINITY, b.first().copied().unwrap_or(p));
    for w in b.windows(2) {
        let (a, c) = (w[0], w[1]);
        let (dx, dy) = (c.x - a.x, c.y - a.y);
        let dd = dx * dx + dy * dy;
        let t = if dd > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / dd).clamp(0.0, 1.0) } else { 0.0 };
        let q = Point2::new(a.x + dx * t, a.y + dy * t);
        let d = dist(p, q);
        if d < best.0 {
            best = (d, q);
        }
    }
    best.1
}

/// One revolution: it leaves the closed walk `a` (first point repeated
/// last) at `a[0]` and arrives on `b[0]` of the closed walk `b` (the same
/// way round, `b[0]` the vertex nearest `a[0]`). Each point of `b` is
/// paired with its foot point on `a` (an offset point and the point of the
/// inner offset that it stands over), and the walk runs from the foot to
/// the point by the share of `b`'s arc length walked: a corner of `b` is
/// reached from the corner of `a` below it, not cut across.
pub(super) fn revolution(a: &[Point2], b: &[Point2]) -> Vec<Point2> {
    let (Some(&a0), Some(&seam)) = (a.first(), b.first()) else { return Vec::new() };
    let total: f64 = b.windows(2).map(|s| dist(s[0], s[1])).sum();
    if total <= 1e-9 {
        return vec![a0, seam];
    }
    let mut out = Vec::with_capacity(b.len() + 1);
    out.push(a0);
    let mut acc = 0.0;
    for j in 1..b.len() {
        acc += dist(b[j - 1], b[j]);
        let t = (acc / total).clamp(0.0, 1.0);
        let f = project(a, b[j]);
        let p = Point2::new(f.x + (b[j].x - f.x) * t, f.y + (b[j].y - f.y) * t);
        if out.last().is_none_or(|&l: &Point2| dist(l, p) > 1e-6) {
            out.push(p);
        }
    }
    // The last point of `b` is its seam again: the walk ends exactly there.
    if let Some(l) = out.last_mut()
        && dist(*l, seam) <= 1e-6
    {
        *l = seam;
    } else {
        out.push(seam);
    }
    out
}

/// Signed area of the triangle `a, b, c` (twice).
fn orient(a: Point2, b: Point2, c: Point2) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// True when the segments `a-b` and `c-d` cross at one point inside both
/// (a touch at an end or along a line is no crossing).
fn crosses(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    let (o1, o2, o3, o4) = (orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b));
    let eps = 1e-12;
    ((o1 > eps && o2 < -eps) || (o1 < -eps && o2 > eps)) && ((o3 > eps && o4 < -eps) || (o3 < -eps && o4 > eps))
}

/// Segments put on a square grid by their boxes, so that a crossing test
/// reads only the segments near the one asked about.
struct SegGrid<'a> {
    segs: &'a [(Point2, Point2)],
    cell: f64,
    buckets: HashMap<(i64, i64), Vec<usize>>,
}

impl<'a> SegGrid<'a> {
    fn new(segs: &'a [(Point2, Point2)]) -> Self {
        let mean = segs.iter().map(|&(a, b)| dist(a, b)).sum::<f64>() / segs.len().max(1) as f64;
        let mut g = SegGrid { segs, cell: (4.0 * mean).max(1e-3), buckets: HashMap::new() };
        for (i, &(a, b)) in segs.iter().enumerate() {
            for key in g.cells(a, b) {
                g.buckets.entry(key).or_default().push(i);
            }
        }
        g
    }

    /// The cells that the box of `a-b` touches; a segment past the cap
    /// reads each bucket.
    fn cells(&self, a: Point2, b: Point2) -> Vec<(i64, i64)> {
        let k = |v: f64| (v / self.cell).floor().clamp(-1e12, 1e12) as i64;
        let (x0, x1, y0, y1) = (k(a.x.min(b.x)), k(a.x.max(b.x)), k(a.y.min(b.y)), k(a.y.max(b.y)));
        if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > 4096 {
            return self.buckets.keys().copied().collect();
        }
        (x0..=x1).flat_map(|x| (y0..=y1).map(move |y| (x, y))).collect()
    }

    fn crossed(&self, a: Point2, b: Point2) -> bool {
        self.cells(a, b).iter().filter_map(|c| self.buckets.get(c)).flatten().any(|&i| {
            let (c, d) = self.segs[i];
            crosses(a, b, c, d)
        })
    }
}

/// Even-odd test of `p` against the closed ring `pts`.
fn inside(p: Point2, pts: &[Point2]) -> bool {
    let n = pts.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
            c = !c;
        }
    }
    c
}

/// True when the walk `rev` from a point of the ring `inner` to a point of
/// the ring `outer` (`inner` inside `outer`) stays in the band between
/// them: it crosses no segment of the two rings and not itself, and each
/// point between its two ends is inside `outer` and outside `inner` (a walk
/// through a ring vertex touches, and does not cross, the ring).
pub(super) fn stays_in_band(inner: &[Point2], outer: &[Point2], rev: &[Point2]) -> bool {
    if rev.len() < 2 {
        return false;
    }
    let mid = &rev[1..rev.len() - 1];
    if !mid.iter().all(|&p| inside(p, outer) && !inside(p, inner)) {
        return false;
    }
    let mut segs = Vec::new();
    for w in [inner, outer] {
        segs.extend((0..w.len()).map(|i| (w[i], w[(i + 1) % w.len()])));
    }
    let own: Vec<(Point2, Point2)> = rev.windows(2).map(|s| (s[0], s[1])).collect();
    let (walls, mine) = (SegGrid::new(&segs), SegGrid::new(&own));
    own.iter().all(|&(a, b)| !walls.crossed(a, b) && !mine.crossed(a, b))
}

#[cfg(test)]
mod tests {
    use super::{Point2, lap_from, revolution, stays_in_band};

    fn circle(r: f64, n: usize) -> Vec<Point2> {
        (0..n).map(|i| {
            let t = std::f64::consts::TAU * i as f64 / n as f64;
            Point2::new(r * t.cos(), r * t.sin())
        }).collect()
    }

    /// A revolution between two circles leaves the inner one at its seam,
    /// grows by the gap in one turn, ends on the outer seam and stays in
    /// the band.
    #[test]
    fn a_revolution_grows_from_one_ring_to_the_next_in_one_turn() {
        let (a, b) = (circle(5.0, 200), circle(6.0, 200));
        let rev = revolution(&lap_from(&a, 0), &lap_from(&b, 0));
        assert_eq!(rev.first().copied(), Some(a[0]));
        assert_eq!(rev.last().copied(), Some(b[0]));
        let radii: Vec<f64> = rev.iter().map(|p| p.x.hypot(p.y)).collect();
        assert!(radii.windows(2).all(|w| w[1] >= w[0] - 1e-9), "the radius grows along the turn");
        assert!(stays_in_band(&a, &b, &rev));
        // Through a vertex of the outer ring and out, and into the inner ring.
        let out = [Point2::new(5.5, 0.0), Point2::new(7.0, 0.0), Point2::new(5.9, 0.1)];
        assert!(!stays_in_band(&a, &b, &out), "a walk across the outer ring leaves the band");
        let into = [Point2::new(5.0, 0.0), Point2::new(4.0, 0.3), Point2::new(6.0, 0.0)];
        assert!(!stays_in_band(&a, &b, &into), "a walk into the inner ring leaves the band");
    }
}
