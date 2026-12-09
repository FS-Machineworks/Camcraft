//! The rapid proof of a posed path (#6264): a rapid that holds a lean at
//! either end is proved in air for its WHOLE move by a rapid model, not
//! only at its two ends. The tip-linear model of a cut
//! ([`super::stamp_between`]) is not the model of a rapid: many controls
//! move G0 as a dogleg (each axis at its own rate), and the plan's
//! tolerance does not bound a rapid.
//!
//! The model: a posed rapid posts under tool-tip control (the posts
//! refuse a tilted move without it), so the control moves the TIP on the
//! programmed axes X, Y and Z of the part frame. Each programmed axis
//! runs monotone from its start to its end: a straight G0 and each
//! dogleg order are such paths. So the tip stays in the axis-aligned box
//! `B` of the move's two ends, whatever the control does.
//!
//! - **A held pose** (no turn): the flute's column of each tip `x` in
//!   `B` is `x + s a`, `s` in `[r, r + L]` from the ball centre out to
//!   past the part's shell. The union of the columns is the zonotope
//!   `Z = B + [r a, (r + L) a]` (a Minkowski sum). A facet comes nearer
//!   than the floor `r - tol` to `Z` only if a vertex of it is in `Z`, or
//!   it comes that near to the boundary of `Z`. Each face of `Z` is a face
//!   of `B` moved to one end of the segment, or an edge of `B` swept along
//!   it, so the boundary is in those 24 parallelograms. Their distance to
//!   each facet is the exact triangle-triangle distance of `stamp_sweep`:
//!   no sample spacing, so no edge or vertex of the part hides between
//!   samples.
//! - **A pose turn**: the axis path between the two poses depends on the
//!   machine's rotary axes, which the plan does not know. The turn is
//!   proved only above the part: both poses point up (`a_z >= 0`; a tilt
//!   axis that runs monotone between two tilts of 90 deg or less tilts no
//!   further between them, so each column point stands over its tip),
//!   and the lowest tip of `B` stands the floor over the part's top. Any
//!   other turn is not proved.
//!
//! Not covered (decision file): a control without tool-tip control that
//! runs a dogleg in its own machine frame under a turned table. Its
//! path leaves `B`; the post's joint mode owns that case.
//!
//! A move not proved is refused by name ([`rapid_refusal`]); the caller
//! fails closed, never posts it.
//!
//! Provenance: the Minkowski sum of a box and a segment (a zonotope) and
//! its faces are elementary convex geometry; dogleg (non-interpolated)
//! G0 is documented machine-tool practice (RS-274 leaves the G0 path to
//! the control). Our own design notes; no vendor material consulted.

use crate::geometry::{Point3, Triangle};
use crate::machining2d::GenError;

use super::stamp_between::{facet_boxes, Motion, Sweep, SLACK};
use super::stamp_flank::unit_axis;
use super::stamp_pose::Mesh;
use super::stamp_sweep::tri_tri_gap;

/// The largest turn (rad) read as a held pose: a pose restated through
/// a float round trip turns by about 1e-16, which `acos` reads as 1e-8.
/// The column of a turn this small moves at most the turn times its
/// lever, which the proof adds to the floor.
const HELD: f64 = 1e-6;

/// The angle between two unit axes, exact near zero (`atan2` of the
/// cross and dot products, not `acos`).
fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let s = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
    s.atan2(a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
}

fn xyz(p: Point3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn pt(v: [f64; 3]) -> Point3 {
    Point3::new(v[0], v[1], v[2])
}

/// Prove the rapid `m` (ball radius `r`) in air to `tol` on `mesh` under
/// the rapid model of the module: [`Sweep::Clear`] or
/// [`Sweep::Unproved`].
pub(super) fn rapid_proved(m: Motion, r: f64, tol: f64, mesh: &Mesh) -> Sweep {
    let finite = |p: Point3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
    if !(unit_axis(m.a0) && unit_axis(m.a1) && finite(m.tip0) && finite(m.tip1) && r.is_finite() && r > 0.0) {
        return Sweep::Unproved;
    }
    let tol = if tol.is_finite() { tol.max(0.0) } else { return Sweep::Unproved };
    let floor = (r - tol).max(1e-6);
    let b = &mesh.bounds;
    if mesh.facets.is_empty() {
        return Sweep::Clear;
    }
    if !b.iter().all(|v| v.is_finite()) {
        return Sweep::Unproved;
    }
    let (p0, p1) = (xyz(m.tip0), xyz(m.tip1));
    let lo = [p0[0].min(p1[0]), p0[1].min(p1[1]), p0[2].min(p1[2])];
    let hi = [p0[0].max(p1[0]), p0[1].max(p1[1]), p0[2].max(p1[2])];
    let th = angle(m.a0, m.a1);
    if th > HELD {
        // A turn: proved only above the part, with both poses up. A pose
        // level to 1e-9 (a float round trip) dips its column at most that
        // much per mm, over the column's reach across the shell and box.
        let dip = 1e-9;
        let up = m.a0[2] >= -dip && m.a1[2] >= -dip;
        let span: f64 = (0..3).map(|i| (b[i + 3].max(hi[i]) - b[i].min(lo[i])).powi(2)).sum::<f64>().sqrt();
        let need = floor + SLACK + dip * (r + span);
        return if up && need.is_finite() && lo[2] - b[5] >= need { Sweep::Clear } else { Sweep::Unproved };
    }
    let a = m.a0;
    // The column's length: past the farthest corner of the shell grown
    // by the floor, from each corner of the box's first column point.
    let mut len = 0.0f64;
    for k in 0..8 {
        let c = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        for j in 0..8 {
            let q = [
                if j & 1 == 0 { b[0] - floor } else { b[3] + floor },
                if j & 2 == 0 { b[1] - floor } else { b[4] + floor },
                if j & 4 == 0 { b[2] - floor } else { b[5] + floor },
            ];
            let d: f64 = (0..3).map(|i| (q[i] - c[i] - a[i] * r).powi(2)).sum();
            len = len.max(d.sqrt());
        }
    }
    // A held pose turned by at most HELD moves each column point by at
    // most its lever times the turn.
    let need = floor + th * (r + len);
    if !(len.is_finite() && need.is_finite()) {
        return Sweep::Unproved;
    }
    let z = Zono { lo, hi, s0: [a[0] * r, a[1] * r, a[2] * r], seg: [a[0] * len, a[1] * len, a[2] * len] };
    if z.clear(mesh, need) { Sweep::Clear } else { Sweep::Unproved }
}

/// The swept columns of a held-pose rapid: the box `[lo, hi]` of tips
/// plus the segment `s0 + t seg`, `t` in `[0, 1]`.
struct Zono {
    lo: [f64; 3],
    hi: [f64; 3],
    s0: [f64; 3],
    seg: [f64; 3],
}

impl Zono {
    /// Whether `p` is in the zonotope (its border included): some `t` in
    /// `[0, 1]` puts `p - s0 - t seg` in the box.
    fn holds(&self, p: Point3) -> bool {
        let p = xyz(p);
        // A point that is not finite fails closed: it reads as in.
        if !p.iter().all(|v| v.is_finite()) {
            return true;
        }
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for i in 0..3 {
            let (a, b) = (p[i] - self.s0[i] - self.hi[i], p[i] - self.s0[i] - self.lo[i]);
            let d = self.seg[i];
            if d.abs() <= 1e-15 {
                if !(a <= 0.0 && b >= 0.0) {
                    return false;
                }
            } else {
                let (u, v) = (a / d, b / d);
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
            }
        }
        // A NaN bound fails closed: the point reads as in.
        t0 <= t1 || t0.is_nan() || t1.is_nan()
    }

    /// The boundary of the zonotope as parallelograms `(o, u, v)`: the six
    /// box faces at each end of the segment, and the twelve box edges
    /// swept along it.
    fn faces(&self) -> Vec<([f64; 3], [f64; 3], [f64; 3])> {
        let ext = [self.hi[0] - self.lo[0], self.hi[1] - self.lo[1], self.hi[2] - self.lo[2]];
        let unit = |i: usize, l: f64| {
            let mut v = [0.0; 3];
            v[i] = l;
            v
        };
        let shift = |p: [f64; 3], d: [f64; 3]| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        let end = shift(self.s0, self.seg);
        let mut out = Vec::with_capacity(24);
        for i in 0..3 {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            for side in [self.lo[i], self.hi[i]] {
                let mut o = self.lo;
                o[i] = side;
                for s in [self.s0, end] {
                    out.push((shift(o, s), unit(j, ext[j]), unit(k, ext[k])));
                }
            }
            // The four edges along axis `i`, swept along the segment.
            for (cj, ck) in [(self.lo[j], self.lo[k]), (self.lo[j], self.hi[k]), (self.hi[j], self.lo[k]), (self.hi[j], self.hi[k])] {
                let mut o = self.lo;
                o[j] = cj;
                o[k] = ck;
                out.push((shift(o, self.s0), unit(i, ext[i]), self.seg));
            }
        }
        out
    }

    /// Whether every facet stands at least `need` from the zonotope.
    fn clear(&self, mesh: &Mesh, need: f64) -> bool {
        let faces = self.faces();
        let add = |p: [f64; 3], d: [f64; 3]| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        let halves: Vec<[Point3; 3]> = faces
            .iter()
            .flat_map(|&(o, u, v)| {
                let (ou, ov) = (add(o, u), add(o, v));
                let (o, ou, ouv, ov) = (pt(o), pt(ou), pt(add(ou, v)), pt(ov));
                [[o, ou, ouv], [o, ouv, ov]]
            })
            .collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for h in &halves {
            for c in h {
                for (i, x) in xyz(*c).into_iter().enumerate() {
                    lo[i] = lo[i].min(x);
                    hi[i] = hi[i].max(x);
                }
            }
        }
        let gap = |bx: &[f64; 6]| (0..3).map(|i| (bx[i] - hi[i]).max(lo[i] - bx[i + 3]).max(0.0).powi(2)).sum::<f64>().sqrt();
        for (f, bx) in mesh.facets.iter().zip(mesh.boxes) {
            let g = gap(bx);
            if g.is_nan() {
                return false;
            }
            if g >= need {
                continue;
            }
            if !self.near_clear(f, &halves, need) {
                return false;
            }
        }
        true
    }

    /// One facet near the zonotope's box: no vertex in it, and each half
    /// of each face at least `need` away (a NaN read fails closed).
    fn near_clear(&self, f: &Triangle, halves: &[[Point3; 3]], need: f64) -> bool {
        if [f.a, f.b, f.c].into_iter().any(|p| self.holds(p)) {
            return false;
        }
        let tri = [f.a, f.b, f.c];
        halves.iter().all(|h| {
            let d = tri_tri_gap(h, &tri);
            d.is_finite() && d >= need - SLACK
        })
    }
}

/// Whether the posed rapid from `from` (pose `a0`) to `to` (pose `a1`),
/// ball radius `r`, is proved in air to `tol` on `facets` under the
/// rapid model of the module - the test of the swarf guard (#6264).
pub fn rapid_in_air(from: Point3, a0: [f64; 3], to: Point3, a1: [f64; 3], facets: &[Triangle], r: f64, tol: f64) -> bool {
    let boxes = facet_boxes(facets);
    let mesh = Mesh::new(facets, &boxes);
    rapid_proved(Motion { tip0: from, a0, tip1: to, a1 }, r, tol, &mesh) == Sweep::Clear
}

/// How far a link swing from `tip_out` (pose `p`) to `tip_swung` (pose
/// `q`) rises first (#6264): zero where the rapid model proves the swing
/// where it stands (to the ball's full radius), else the rise that takes
/// the lower tip to `clearance` - the link then rises straight up under
/// `p`, swings there, and comes straight down under `q`. A straight rise
/// or descent under a held pose is one axis, so the guard proves it
/// exactly; the swing above the part is proved by the turn rule. Zero
/// where no rise helps: the guard then refuses the swing by name.
pub(super) fn swing_rise(tip_out: Point3, p: [f64; 3], tip_swung: Point3, q: [f64; 3], r: f64, clearance: f64, mesh: &Mesh) -> f64 {
    let here = Motion { tip0: tip_out, a0: p, tip1: tip_swung, a1: q };
    if rapid_proved(here, r, 0.0, mesh) == Sweep::Clear {
        return 0.0;
    }
    let dz = clearance - tip_out.z.min(tip_swung.z);
    if dz.is_finite() && dz > 0.0 { dz } else { 0.0 }
}

/// The refusal of a rapid that [`rapid_proved`] does not prove.
pub(super) fn rapid_refusal(mv: usize, m: Motion, tol: f64) -> GenError {
    let turn = angle(m.a0, m.a1).to_degrees();
    let why = if turn > HELD.to_degrees() {
        "turns its pose beside or under the part's top, where the rotary path of the machine is not known"
    } else {
        "is not proved in air for each straight or dogleg path between its ends"
    };
    GenError::Invalid(format!(
        "swarf rapid between its move ends at move {mv} (tip {:.3}, {:.3}, {:.3} to {:.3}, {:.3}, {:.3}, \
         pose turn {turn:.1} deg): the flute {why} (tolerance {tol}) - refused: a rapid under a lean is \
         proved for its whole move, not only at its ends",
        m.tip0.x, m.tip0.y, m.tip0.z, m.tip1.x, m.tip1.y, m.tip1.z
    ))
}

#[cfg(test)]
#[path = "stamp_rapid_tests.rs"]
mod tests;
