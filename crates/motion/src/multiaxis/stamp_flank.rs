//! The dense flank proof of a swarf pose (#6021), split out of
//! `stamp_link` at the AGENTS 400-line seam: the flute's column from
//! the ball centre is proved in air at EVERY point, not only at its
//! samples. Samples every half radius alone let a facet edge or vertex
//! stand between two clear samples up to r(1 - cos(asin(1/4))) deeper
//! (0.095 mm for a 3 mm radius) - more than a swarf tolerance.
//!
//! The bound: for a point x between two samples e1 and e2 of a column
//! (a span of length L) and q the nearest mesh point to x, one of the
//! two samples sees q at no more than sqrt(|x - q|^2 + L^2 / 4). So
//! where both samples stand at least `f` from the mesh, every point
//! between them stands at least sqrt(f^2 - L^2 / 4). A span whose
//! bound falls short of the floor is halved until it is proved, a
//! sample is in, or the read budget is spent - and a spent budget
//! fails closed (the pose is not proved), never passes.
//!
//! Provenance: elementary Euclidean geometry (the triangle inequality
//! on the nearest point); our own design notes. No vendor material
//! consulted.

use crate::geometry::Point3;

/// The most distance reads one column proof may spend; a column that
/// would need more is not proved.
const MAX_READS: usize = 8192;

/// Whether every point `c + s a`, `s` in `[0, exit]`, stands at least
/// `min` from every facet. `read(p, cap)` is the distance from `p` to
/// the mesh, capped at `cap`. The centre (`s = 0`) is a sample: a ball
/// in deeper than the floor has no flank in air either.
pub(super) fn column_proved(
    c: Point3,
    a: [f64; 3],
    min: f64,
    exit: f64,
    read: impl Fn(Point3, f64) -> f64,
) -> bool {
    if !(min.is_finite() && min > 0.0 && exit.is_finite() && exit >= 0.0) {
        return false;
    }
    // The coarse span: half the floor (the old half-radius step), wider
    // only on a long column so the coarse pass stays inside the budget.
    let coarse = (min * 0.5).max(exit / (MAX_READS / 8) as f64).max(1e-3);
    // A read past `cap` proves a whole coarse span on its own.
    let cap = (min * min + coarse * coarse * 0.25).sqrt() * (1.0 + 1e-9);
    let at = |s: f64| read(Point3::new(c.x + a[0] * s, c.y + a[1] * s, c.z + a[2] * s), cap);
    let k = ((exit / coarse).ceil() as usize).max(1);
    if k > MAX_READS / 2 {
        return false;
    }
    let mut reads = k + 1;
    let mut stack: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut prev = (0.0, at(0.0));
    for j in 1..=k {
        let s = exit * j as f64 / k as f64;
        let next = (s, at(s));
        stack.push((prev.0, prev.1, next.0, next.1));
        prev = next;
        while let Some((sa, fa, sb, fb)) = stack.pop() {
            let f = fa.min(fb);
            if !(f >= min) {
                return false;
            }
            let h = (sb - sa) * 0.5;
            if f * f - h * h >= min * min {
                continue;
            }
            reads += 1;
            if reads > MAX_READS {
                return false;
            }
            let sm = sa + h;
            let fm = at(sm);
            stack.push((sa, fa, sm, fm));
            stack.push((sm, fm, sb, fb));
        }
    }
    true
}
