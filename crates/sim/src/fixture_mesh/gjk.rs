//! Separation of two convex shapes by the Gilbert-Johnson-Keerthi
//! search (#339): is there a plane holding them apart by more than a
//! margin? The narrow phase of the fixture mesh law - a swept tool band
//! against one triangle, or against one BVH node's box.
//!
//! Provenance: Gilbert, Johnson, Keerthi, "A fast procedure for
//! computing the distance between complex objects in three-dimensional
//! space", IEEE J. Robotics and Automation 4(2), 1988; the lower-bound
//! termination of van den Bergen, "A Fast and Robust GJK Implementation
//! for Collision Detection of Convex Objects", J. Graphics Tools 4(2),
//! 1999; the closest-point-on-simplex routines of Ericson, "Real-Time
//! Collision Detection", 2005, ch. 5.1. Our own code.
//!
//! ## Why the answer is conservative
//!
//! "Separated" is only ever returned on a PROOF: a direction `v` and a
//! support point `w` of the difference set A - B in direction `-v`, with
//! `v.w / |v| > margin`. That is the supporting-hyperplane bound - every
//! point x of A - B has `x.v >= w.v` - so every point of A sits more than
//! `margin` from every point of B. The proof needs nothing from the
//! simplex arithmetic: rounding or a degenerate simplex there can only
//! slow the search or end it early, and an unfinished search answers
//! "not separated" (a hit). The supports below are exact for the shapes
//! they name, so the bound is exact up to float dust far below
//! `FIXTURE_HIT_TOL`.

pub(super) type V = [f64; 3];

pub(super) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(super) fn scale(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(super) fn neg(a: V) -> V {
    [-a[0], -a[1], -a[2]]
}

/// A convex shape known by its support mapping: the point of the shape
/// farthest along `d`.
pub(super) trait Support {
    fn support(&self, d: V) -> V;
}

/// A tool band swept along a straight tip segment: the cylinder of
/// radius `r` about the unit axis `a`, standing `lo..hi` along it from
/// the tip, carried from `p0` to `p1` with its axis held. Exactly the
/// Minkowski sum segment + axial segment + disc normal to `a` - convex,
/// so its support is the sum of the three supports. `a` = +Z is the
/// upright band of the prismatic laws (#339 slice 1); any other unit
/// axis is a posed band (slice 3).
#[derive(Clone, Copy, Debug)]
pub(super) struct SweptBand {
    pub p0: V,
    pub p1: V,
    pub a: V,
    pub lo: f64,
    pub hi: f64,
    pub r: f64,
}

/// The upright axis.
pub(super) const UP: V = [0.0, 0.0, 1.0];

impl Support for SweptBand {
    fn support(&self, d: V) -> V {
        let run = sub(self.p1, self.p0);
        let mut p = if dot(d, run) > 0.0 { self.p1 } else { self.p0 };
        if self.a == UP {
            // The upright band, float for float as slice 1 wrote it.
            p[2] += if d[2] > 0.0 { self.hi } else { self.lo };
            let h = d[0].hypot(d[1]);
            if h > 0.0 && h.is_finite() {
                p[0] += self.r * d[0] / h;
                p[1] += self.r * d[1] / h;
            }
            return p;
        }
        let da = dot(d, self.a);
        p = add(p, scale(self.a, if da > 0.0 { self.hi } else { self.lo }));
        // The disc's support: `d` with its axial part removed, scaled
        // to the radius (none when `d` runs along the axis). Guard
        // against cancellation when `d` is parallel to `a` (scaling
        // ~1e-16 noise to `r` can shoot `r` axially), and
        // re-orthogonalize so the radial term stays in the disc plane.
        let d_len = dot(d, d).sqrt();
        let perp = sub(d, scale(self.a, da));
        let perp = sub(perp, scale(self.a, dot(perp, self.a)));
        let h = dot(perp, perp).sqrt();
        if h > 1e-12 * d_len && h.is_finite() {
            p = add(p, scale(perp, self.r / h));
        }
        p
    }
}

impl SweptBand {
    /// The band's axis-aligned bounds: the parallelogram's corners
    /// (segment + axial segment), grown per axis by the disc's own
    /// extent `r * sqrt(1 - a_k^2)`.
    pub(super) fn bounds(&self) -> (V, V) {
        let mut lo = [0.0; 3];
        let mut hi = [0.0; 3];
        for k in 0..3 {
            let (s0, s1) = (self.a[k] * self.lo, self.a[k] * self.hi);
            let disc = self.r * (1.0 - self.a[k] * self.a[k]).max(0.0).sqrt();
            lo[k] = self.p0[k].min(self.p1[k]) + s0.min(s1) - disc;
            hi[k] = self.p0[k].max(self.p1[k]) + s0.max(s1) + disc;
        }
        (lo, hi)
    }
}

/// A triangle (or a degenerate one: the support is still its hull's).
pub(super) struct Tri(pub [V; 3]);

impl Support for Tri {
    fn support(&self, d: V) -> V {
        let [a, b, c] = self.0;
        let (da, db, dc) = (dot(a, d), dot(b, d), dot(c, d));
        if da >= db && da >= dc {
            a
        } else if db >= dc {
            b
        } else {
            c
        }
    }
}

/// An axis-aligned box.
pub(super) struct Boxed {
    pub lo: V,
    pub hi: V,
}

impl Support for Boxed {
    fn support(&self, d: V) -> V {
        [0, 1, 2].map(|k| if d[k] > 0.0 { self.hi[k] } else { self.lo[k] })
    }
}

/// Search cap: a search this long without a proof answers "hit".
const MAX_ITERS: usize = 48;
/// Relative progress under which the search has converged.
const REL_EPS: f64 = 1e-12;

/// Is there a plane holding `a` and `b` more than `margin` apart?
/// `true` only with a proof (module header); anything else - touching,
/// overlapping, non-finite input, an exhausted search - is `false`.
pub(super) fn separated(a: &impl Support, b: &impl Support, margin: f64) -> bool {
    let cso = |d: V| sub(a.support(d), b.support(neg(d)));
    let mut v = cso([1.0, 0.0, 0.0]);
    let mut simplex: Vec<V> = Vec::with_capacity(4);
    for _ in 0..MAX_ITERS {
        let vv = dot(v, v);
        if !vv.is_finite() || vv <= 1e-30 {
            return false;
        }
        let w = cso(neg(v));
        let vw = dot(v, w);
        if !vw.is_finite() {
            return false;
        }
        // The proof: the whole difference set lies past the plane
        // x.v = w.v, which stands vw/|v| from the origin.
        if vw > 0.0 && vw > margin * vv.sqrt() {
            return true;
        }
        if vv - vw <= REL_EPS * vv {
            return false; // converged within the margin: contact
        }
        simplex.push(w);
        match closest(&mut simplex) {
            Some(nv) => v = nv,
            None => return false,
        }
    }
    false
}

/// The point of the simplex's hull closest to the origin, reducing the
/// simplex to the smallest face holding it. None: the origin is inside
/// a solid tetrahedron (overlap).
pub(super) fn closest(s: &mut Vec<V>) -> Option<V> {
    match s.len() {
        1 => Some(s[0]),
        2 => {
            let (p, keep) = on_segment(s[0], s[1]);
            *s = keep;
            Some(p)
        }
        3 => {
            let (p, keep) = on_triangle(s[0], s[1], s[2]);
            *s = keep;
            Some(p)
        }
        _ => on_tetra(s),
    }
}

fn on_segment(a: V, b: V) -> (V, Vec<V>) {
    let ab = sub(b, a);
    let den = dot(ab, ab);
    let t = if den > 0.0 { (-dot(a, ab) / den).clamp(0.0, 1.0) } else { 0.0 };
    if t <= 0.0 {
        (a, vec![a])
    } else if t >= 1.0 {
        (b, vec![b])
    } else {
        (add(a, scale(ab, t)), vec![a, b])
    }
}

/// Ericson's ClosestPtPointTriangle (Voronoi regions), with the origin
/// as the query point, returning the feature that holds the answer.
pub(super) fn on_triangle(a: V, b: V, c: V) -> (V, Vec<V>) {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), neg(a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, vec![a]);
    }
    let bp = neg(b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, vec![b]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return (add(a, scale(ab, t)), vec![a, b]);
    }
    let cp = neg(c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, vec![c]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return (add(a, scale(ac, t)), vec![a, c]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (add(b, scale(sub(c, b), t)), vec![b, c]);
    }
    let den = va + vb + vc;
    if den.abs() <= 0.0 || !den.is_finite() {
        // A collinear simplex: the best of its edges.
        return best_edge(a, b, c);
    }
    let (v, w) = (vb / den, vc / den);
    (add(a, add(scale(ab, v), scale(ac, w))), vec![a, b, c])
}

fn best_edge(a: V, b: V, c: V) -> (V, Vec<V>) {
    let cands = [on_segment(a, b), on_segment(b, c), on_segment(a, c)];
    let mut best = cands[0].clone();
    for cand in cands.into_iter().skip(1) {
        if dot(cand.0, cand.0) < dot(best.0, best.0) {
            best = cand;
        }
    }
    best
}

/// Scale-invariant tolerance for treating a tetrahedron face as flat or
/// the origin as lying on its plane in [`on_tetra`] (#9941).
const TETRA_FLAT_EPS: f64 = 1e-9;

/// The closest point of a tetrahedron: the origin strictly inside all
/// four face planes is overlap (None); otherwise the nearest of the
/// faces the origin lies outside of - every face when the tetrahedron
/// is flat or nearly flat, so rounding on a coplanar disc/face never
/// fakes strict interior (#9941).
fn on_tetra(s: &mut Vec<V>) -> Option<V> {
    let (a, b, c, d) = (s[0], s[1], s[2], s[3]);
    let faces = [(a, b, c, d), (a, c, d, b), (a, d, b, c), (b, d, c, a)];
    let mut outside_any = false;
    let mut best: Option<(V, Vec<V>)> = None;
    for &(p, q, r, opp) in &faces {
        let n = cross(sub(q, p), sub(r, p));
        let nl = dot(n, n).sqrt();
        let opp_d = sub(opp, p);
        let opp_len = dot(opp_d, opp_d).sqrt();
        let p_len = dot(p, p).sqrt();
        let side_o = dot(neg(p), n);
        let side_opp = dot(opp_d, n);
        let flat = !nl.is_finite()
            || nl == 0.0
            || side_opp.abs() <= TETRA_FLAT_EPS * nl * opp_len;
        let on_plane = side_o.abs() <= TETRA_FLAT_EPS * nl * p_len;
        if flat || on_plane || side_o * side_opp <= 0.0 {
            outside_any = true;
            let cand = on_triangle(p, q, r);
            if best.as_ref().is_none_or(|b| dot(cand.0, cand.0) < dot(b.0, b.0)) {
                best = Some(cand);
            }
        }
    }
    if !outside_any {
        return None;
    }
    let (p, keep) = best?;
    *s = keep;
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn f64(&mut self) -> f64 {
            (self.next() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
        }
        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.f64()
        }
    }

    fn unit(v: V) -> V {
        let l = dot(v, v).sqrt();
        scale(v, 1.0 / l)
    }

    /// Independent exact minimum projection of a stationary cylinder along unit `u`
    /// without calling `SweptBand::support`.
    fn exact_band_min(band: &SweptBand, u: V) -> f64 {
        let ua = dot(u, band.a);
        let lo = dot(u, add(band.p0, scale(band.a, band.lo)));
        let hi = dot(u, add(band.p0, scale(band.a, band.hi)));
        let sin_theta = (1.0 - ua * ua).max(0.0).sqrt();
        lo.min(hi) - band.r * sin_theta
    }

    /// Independent separating-plane check against an exact closed-form cylinder
    /// projection (shares no code with `SweptBand::support` or `separated`).
    fn independent_gap_above(band: &SweptBand, tri: &Tri, margin: f64) -> Option<f64> {
        let [t0, t1, t2] = tri.0;
        let edges = [sub(t1, t0), sub(t2, t1), sub(t0, t2)];
        let mut dirs = vec![band.a, cross(edges[0], edges[1])];
        for e in edges {
            dirs.push(cross(e, band.a));
            dirs.push(cross(cross(edges[0], edges[1]), e));
        }
        let c_tri = scale(add(add(t0, t1), t2), 1.0 / 3.0);
        let c_band = add(band.p0, scale(band.a, 0.5 * (band.lo + band.hi)));
        dirs.push(sub(c_band, c_tri));
        for v in [t0, t1, t2] {
            dirs.push(sub(c_band, v));
            let dv = sub(v, band.p0);
            let h = dot(dv, band.a).clamp(band.lo, band.hi);
            dirs.push(sub(v, add(band.p0, scale(band.a, h))));
        }
        let golden = std::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
        for i in 0..120 {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / 120.0;
            let r = (1.0 - z * z).max(0.0).sqrt();
            let th = golden * i as f64;
            dirs.push([r * th.cos(), r * th.sin(), z]);
        }
        let mut best = None;
        for d in dirs {
            let l = dot(d, d).sqrt();
            if !(l > 1e-12 && l.is_finite()) {
                continue;
            }
            for s in [1.0, -1.0] {
                let u = scale(d, s / l);
                let band_min = exact_band_min(band, u);
                let tri_max = dot(u, t0).max(dot(u, t1)).max(dot(u, t2));
                let g = band_min - tri_max;
                if g > margin && best.is_none_or(|b| g > b) {
                    best = Some(g);
                }
            }
        }
        best
    }

    #[test]
    fn swept_band_support_along_axis_has_no_radial_blowup() {
        let a = unit([0.36189150018113514, -0.2888244204454294, 0.8863492518477181]);
        let p = [34.54757624931905, -21.518621528475478, 31.913752032571303];
        let band = SweptBand { p0: p, p1: p, a, lo: 0.0, hi: 40.0, r: 31.5 };
        for (dir, want_h) in [(a, 40.0), (neg(a), 0.0)] {
            let sup = band.support(dir);
            let axial = dot(sub(sup, p), a);
            let err = sub(sup, add(p, scale(a, want_h)));
            assert!(
                (axial - want_h).abs() < 1e-12 && dot(err, err).sqrt() < 1e-12,
                "support along axis drifted: want h={want_h}, got axial={axial}, err={err:?}"
            );
        }
    }

    #[test]
    fn issue_9941_reported_pair_is_separated() {
        let a = unit([-0.010648, -0.625356, 0.780267]);
        let band = SweptBand {
            p0: [-29.937273, -39.537665, 36.789867],
            p1: [-29.937273, -39.537665, 36.789867],
            a,
            lo: 0.0,
            hi: 40.0,
            r: 31.5,
        };
        let tri = Tri([[-30.0, -20.0, 40.0], [30.0, 20.0, 40.0], [-30.0, 20.0, 40.0]]);
        assert!(separated(&band, &tri, 0.05), "reported #9941 pair must be separated");
    }

    #[test]
    fn near_flat_tetrahedron_does_not_fake_interior() {
        // Four nearly coplanar points far from the origin along +Z (rounding sliver).
        let mut s = vec![
            [0.0, 0.0, 10.0],
            [30.0, 0.0, 10.0],
            [0.0, 30.0, 10.0],
            [10.0, 10.0, 10.0 + 1e-12],
        ];
        assert!(closest(&mut s).is_some(), "origin 10 mm outside near-flat tetrahedron cannot be interior");
    }

    #[test]
    fn random_separated_pairs_are_proven_separated() {
        let tris = [
            Tri([[-30.0, -20.0, 40.0], [30.0, 20.0, 40.0], [-30.0, 20.0, 40.0]]),
            Tri([[-30.0, -20.0, 40.0], [30.0, -20.0, 40.0], [30.0, 20.0, 40.0]]),
            Tri([[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, -20.0, 40.0]]),
            Tri([[30.0, -20.0, 0.0], [30.0, 20.0, 40.0], [30.0, -20.0, 40.0]]),
        ];
        let mut rng = Rng(0x9941_cafe_babe_1234);
        let mut false_hits = 0usize;
        let mut worst_gap = 0.0_f64;
        for _ in 0..50_000 {
            let r = if rng.f64() < 0.5 { 8.0 } else { 31.5 };
            let a = unit([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(0.0, 1.0)]);
            let p = [rng.range(-70.0, 70.0), rng.range(-60.0, 60.0), rng.range(-20.0, 60.0)];
            let band = SweptBand { p0: p, p1: p, a, lo: 0.0, hi: 40.0, r };
            let tri = &tris[(rng.next() % 4) as usize];
            if !separated(&band, tri, 0.05) {
                if let Some(gap) = independent_gap_above(&band, tri, 0.05) {
                    false_hits += 1;
                    worst_gap = worst_gap.max(gap);
                }
            }
        }
        assert_eq!(false_hits, 0, "found {false_hits} false hits (worst gap {worst_gap:.4} mm)");
    }

    #[test]
    fn overlapping_and_touching_pairs_are_never_separated() {
        let tri = Tri([[-30.0, -20.0, 40.0], [30.0, 20.0, 40.0], [-30.0, 20.0, 40.0]]);
        let a = unit([0.2, -0.3, 0.9]);
        // Penetrating triangle directly.
        let hit = SweptBand { p0: [0.0, 0.0, 30.0], p1: [0.0, 0.0, 30.0], a, lo: 0.0, hi: 40.0, r: 8.0 };
        assert!(!separated(&hit, &tri, 0.05));
        // Upright band touching z=40 exactly (gap = 0.0 < 0.05).
        let touch = SweptBand { p0: [-10.0, 10.0, 40.0], p1: [-10.0, 10.0, 40.0], a: UP, lo: 0.0, hi: 40.0, r: 8.0 };
        assert!(!separated(&touch, &tri, 0.05));
        // Upright band within margin (gap = 0.04 < 0.05).
        let close = SweptBand { p0: [-10.0, 10.0, 40.04], p1: [-10.0, 10.0, 40.04], a: UP, lo: 0.0, hi: 40.0, r: 8.0 };
        assert!(!separated(&close, &tri, 0.05));
        // Upright band just past margin (gap = 0.06 > 0.05).
        let clear = SweptBand { p0: [-10.0, 10.0, 40.06], p1: [-10.0, 10.0, 40.06], a: UP, lo: 0.0, hi: 40.0, r: 8.0 };
        assert!(separated(&clear, &tri, 0.05));
    }
}
