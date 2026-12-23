//! Law (a)'s meeting depth of two descending chords (#7122, #8220): the line-line intersection of two chords (O'Rourke, "Computational Geometry in C", public material), the Z of each there, and for a chord of a helix the Z at the angle about its centre (a helix is linear in Z over its sweep: the RS-274 G2/G3 with a Z word, public standard) (split from `crossing`; structure only).

use std::f64::consts::FRAC_PI_2;

use crate::cl::Move;
use crate::geo2d::Point2;

/// How near in Z two descents must pass their XY meeting point to share
/// a depth there, mm (#7122): 5e-3, the verifier's own cutting
/// tolerance. Two planar chords share a depth only on one plane; a
/// descent is at one depth at each XY point, so the depth it shares with
/// another chord is the one at the point where they cross.
pub const DESCENT_DEPTH_TOL: f64 = 5e-3;

/// Below this sine of the angle between two chords their meeting point
/// is ill-conditioned along the chords (#7122), so the law keeps its
/// whole-band reading for the pair.
const MEET_SIN_MIN: f64 = 1e-3;

/// How law (a) reads a feed chord's depth along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Along {
    /// Not read: the whole-band rule decides (a vertical-plane arc, whose
    /// XY trace says nothing of its depth).
    Band,
    /// The chord is its straight move: Z is linear along it, between the
    /// move's own Z ends (#7122).
    Line,
    /// A chord of an XY arc (#8220): the arc turns about `centre` and its
    /// Z is linear in the angle, from `z0` at the chord's start to `z1` at
    /// its end (`Move::segments3`, the helix law of the stock engines).
    Arc { centre: Point2, z0: f64, z1: f64 },
}

/// The [`Along`] of each of `m`'s `n` chords at `tol` (`Move::chords`).
/// `straight`: the one chord runs from end to end of a move with no arc.
pub(super) fn alongs(m: &Move, n: usize, tol: f64, straight: bool) -> Vec<Along> {
    match m.arc {
        None if straight => vec![Along::Line; n],
        Some(arc) if arc.plane.is_xy() => {
            let s3 = m.segments3(tol);
            if s3.len() != n {
                return vec![Along::Band; n];
            }
            s3.into_iter().map(|(p, q)| Along::Arc { centre: arc.center, z0: p.z, z1: q.z }).collect()
        }
        _ => vec![Along::Band; n],
    }
}

/// A chord for the meeting test: its XY ends, the move's Z ends and how
/// its depth is read. A straight move reads the move's Z ends; an
/// [`Along::Arc`] chord reads its own Z ends, the ones it carries (from
/// `Move::segments3`), not these.
pub(super) type MeetChord = (Point2, Point2, f64, f64, Along);

/// What the meeting point says of a pair whose Z bands overlap: `true`
/// when they share a depth there, or when it cannot be read (a band-only
/// chord, a near-parallel pair). Two straight moves read the exact depths
/// of #7122. A helix chord reads the depth of the helix at the meeting
/// point's angle about its centre, and the pair keeps a margin for the
/// sagitta: where the true curves meet under this chord pair, near where
/// they cross at about the chords' angle, they meet within
/// `(sa + sb) / sin` of the chords' meeting point, and the depth along
/// each can change by its slope times that reach. That is an estimate,
/// not a bound. Chords that cross no steeper than half their joint turn
/// say nothing of the curves' own angle and keep the band. A true meeting
/// under no properly crossing chord pair (two arcs nearer tangent than
/// their chords resolve, a meeting a fraction of a chord from an end) is
/// not seen here at all (#8220 decision record).
pub(super) fn shares_depth(a: MeetChord, b: MeetChord) -> bool {
    let (a0, a1, za0, za1, ka) = a;
    let (b0, b1, zb0, zb1, kb) = b;
    if ka == Along::Band || kb == Along::Band {
        return true;
    }
    let (r, s) = ((a1.x - a0.x, a1.y - a0.y), (b1.x - b0.x, b1.y - b0.y));
    let den = r.0 * s.1 - r.1 * s.0;
    let scale = r.0.hypot(r.1) * s.0.hypot(s.1);
    if !(den.is_finite() && scale.is_finite()) || den.abs() <= MEET_SIN_MIN * scale {
        return true;
    }
    let q = (b0.x - a0.x, b0.y - a0.y);
    let t = ((q.0 * s.1 - q.1 * s.0) / den).clamp(0.0, 1.0);
    let u = ((q.0 * r.1 - q.1 * r.0) / den).clamp(0.0, 1.0);
    let (Some(da), Some(db)) = (depth(a0, a1, (za0, za1), ka, t), depth(b0, b1, (zb0, zb1), kb, u)) else {
        return true;
    };
    // The chords' sine bounds the curves' only when it exceeds what the
    // chords themselves turn: below that the curves may meet near tangent.
    if den.abs() / scale <= ((da.phi + db.phi) / 2.0).min(FRAC_PI_2).sin() {
        return true;
    }
    let reach = (da.sag + db.sag) / (den.abs() / scale);
    let margin = da.slope * (reach + da.sag) + db.slope * (reach + db.sag);
    (da.z - db.z).abs() <= DESCENT_DEPTH_TOL + margin
}

/// One chord's reading at its meeting point: the depth there, the most
/// that depth changes per mm along the move (arc length bounded by
/// `pi / 2` times the chord), the most the curve lies off the chord, and
/// the angle the chord turns about its centre (0 for a straight move).
struct Depth {
    z: f64,
    slope: f64,
    sag: f64,
    phi: f64,
}

/// The depth at parameter `t` along chord `p0`-`p1`; `None` where a helix
/// chord turns a quarter or more (an arc too small for its tolerance),
/// whose angle about the centre is not read.
fn depth(p0: Point2, p1: Point2, (z0, z1): (f64, f64), k: Along, t: f64) -> Option<Depth> {
    let len = (p1.x - p0.x).hypot(p1.y - p0.y);
    match k {
        Along::Band => None,
        Along::Line => Some(Depth { z: z0 + t * (z1 - z0), slope: (z1 - z0).abs() / len, sag: 0.0, phi: 0.0 }),
        Along::Arc { centre: o, z0: c0, z1: c1 } => {
            let m = Point2::new(p0.x + t * (p1.x - p0.x), p0.y + t * (p1.y - p0.y));
            let angle = |u: Point2, v: Point2| {
                let (ux, uy, vx, vy) = (u.x - o.x, u.y - o.y, v.x - o.x, v.y - o.y);
                (ux * vy - uy * vx).abs().atan2(ux * vx + uy * vy)
            };
            let phi = angle(p0, p1);
            if !(phi.is_finite() && phi > 0.0 && phi < FRAC_PI_2) {
                return None;
            }
            let (ra, rb) = ((p0.x - o.x).hypot(p0.y - o.y), (p1.x - o.x).hypot(p1.y - o.y));
            let r = ra.max(rb);
            let f = (angle(p0, m) / phi).clamp(0.0, 1.0);
            // A radius-ramp arc (a spiral, #2520) bows farther off its
            // chord than the circle: take the bound `arc_chords` chords it
            // by, |p''| <= hypot(r, 2 |dr / dtheta|), error |p''| phi^2 / 8.
            let sag = (r * (1.0 - (phi / 2.0).cos())).max(r.hypot(2.0 * (rb - ra).abs() / phi) * phi * phi / 8.0);
            Some(Depth { z: c0 + f * (c1 - c0), slope: FRAC_PI_2 * (c1 - c0).abs() / len, sag, phi })
        }
    }
}
