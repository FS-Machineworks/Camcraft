//! The reach law of the trochoidal slot's forward step (#8137): how high a
//! cusp the loops leave on the channel's walls, and the step past which
//! that cusp is refused by name.
//!
//! Derivation. Each front arc meets a wall of the loop band at one point.
//! Between two of those points `S` apart the wall is cut only by the
//! round of the tool, so a cusp of full depth stays there: the far wall
//! gets no lead along it. Its height at a wall point is the distance from
//! that point to the nearest tool centre, less the tool radius `r`. It is
//! read on the loops that were laid out, so a curved channel's outer wall,
//! where the points stand farther apart, is read as it is.
//!
//! The permitted cusp is `(sqrt(5)/2 - 1) r`, 5.9 % of the tool diameter:
//! what a forward step of one tool radius leaves in the narrowest channel
//! (`sqrt(r^2 + (r/2)^2) - r`). One tool radius of radial bite is a quarter
//! turn of contact, so it is also the widest bite that the default 90
//! degree engagement limit lets through on a straight wall. A cusp of
//! that height is a normal allowance for one finishing contour. A cusp
//! over [`NOTED_PER_D`] of the tool diameter is named in a note.
//!
//! Provenance: our own; plain geometry of circles on our own loop layout
//! (`trochoid_loops`). No vendor material consulted.

use crate::geo2d::Point2;

use super::face::GenError;
use super::trochoid_loops::{END_DEG, El, Layout, Piece, dist};

/// A cusp over this share of the tool diameter is worth a note.
const NOTED_PER_D: f64 = 0.02;

/// Wall points read between two loops.
const SAMPLES: usize = 32;

/// The highest cusp (mm) the loops may leave on a wall.
pub(super) fn permitted_cusp(tool_diameter: f64) -> f64 {
    0.5 * tool_diameter * (0.5 * 5.0f64.sqrt() - 1.0)
}

/// The height (mm) of the highest cusp between two loops of `lay`.
pub(super) fn wall_cusp(lay: &Layout, r: f64) -> f64 {
    let loops = &lay.pieces[..lay.loops.min(lay.pieces.len())];
    let mut worst = 0.0f64;
    for k in 1..loops.len() {
        let near = &loops[k.saturating_sub(3)..(k + 3).min(loops.len())];
        let (a, b) = (&loops[k - 1], &loops[k]);
        let (Some(na), Some(nb)) = (normal(a, lay.ccw), normal(b, lay.ccw)) else { continue };
        // The far wall, where the arcs end, then the lead's wall.
        for (p, q, side) in [(a.end(), b.end(), 1.0), (a.start, b.start, -1.0)] {
            let (na, nb) = (scaled(na, side), scaled(nb, side));
            let (wa, wb) = (along(p, na, r), along(q, nb, r));
            for i in 1..SAMPLES {
                let w = wall_point(wa, wb, na, nb, i as f64 / SAMPLES as f64);
                let mut d = near.iter().map(|pc| piece_dist(w, pc)).fold(f64::INFINITY, f64::min);
                if side < 0.0 {
                    d = d.min(seg_dist(w, p, q));
                }
                worst = worst.max(d - r);
            }
        }
    }
    worst
}

/// Refuses by name the forward step `asked` whose layout `lay` leaves more
/// than the permitted cusp on a wall. `cusp_at` reads the cusp of the same
/// channel at a shorter step (`None`: no layout), to name the largest one.
pub(super) fn clears(lay: &Layout, asked: f64, tool_diameter: f64, cusp_at: impl Fn(f64) -> Option<f64>) -> Result<f64, GenError> {
    let cusp = wall_cusp(lay, 0.5 * tool_diameter);
    let most = permitted_cusp(tool_diameter);
    if cusp <= most + 1e-9 {
        return Ok(cusp);
    }
    let holds = |s: f64| cusp_at(s).is_some_and(|c| c <= most + 1e-9);
    let (mut lo, mut hi) = (0.5 * lay.spacing, lay.spacing);
    for _ in 0..12 {
        if holds(lo) {
            break;
        }
        (lo, hi) = (0.5 * lo, lo);
    }
    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        if holds(mid) { lo = mid } else { hi = mid }
    }
    // Rounded down, so the value in the text is always accepted.
    let named = (lo * 1e3).floor() * 1e-3;
    let limit = if holds(named) {
        format!("at most {named:.3} mm for this tool and channel")
    } else {
        "use a much shorter forward step".into()
    };
    Err(GenError::Invalid(format!(
        "trochoidal slot: forward step {asked:.3} mm leaves bands the tool cannot reach ({limit}): cusps {cusp:.3} mm high would stand on the walls, over the {most:.3} mm permitted"
    )))
}

/// The note of a cusp worth a finishing pass; `None` for a small one.
pub(super) fn cusp_note(cusp: f64, tool_diameter: f64) -> Option<String> {
    (cusp > NOTED_PER_D * tool_diameter).then(|| {
        format!("trochoidal slot: the loops leave cusps up to {cusp:.3} mm high on the walls - finish the walls with a contour, or use a shorter forward step")
    })
}

fn scaled(n: Point2, k: f64) -> Point2 {
    Point2::new(n.x * k, n.y * k)
}

fn along(p: Point2, n: Point2, d: f64) -> Point2 {
    Point2::new(p.x + n.x * d, p.y + n.y * d)
}

/// The unit normal of the wall a loop ends on, outward: its front arc
/// meets that wall [`END_DEG`] short of the arc's own radius.
fn normal(pc: &Piece, ccw: bool) -> Option<Point2> {
    let El::Arc { center, to, .. } = *pc.cut.last()?;
    let rho = dist(center, to);
    if rho <= 1e-12 {
        return None;
    }
    let (x, y) = ((to.x - center.x) / rho, (to.y - center.y) / rho);
    let turn = if ccw { END_DEG } else { -END_DEG }.to_radians();
    Some(Point2::new(x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos()))
}

/// The wall between two points with their outward normals, at `t`: the
/// chord, bulged as the circle through both is.
fn wall_point(a: Point2, b: Point2, na: Point2, nb: Point2, t: f64) -> Point2 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let turn = (na.x * nb.y - na.y * nb.x).atan2(na.x * nb.x + na.y * nb.y).abs();
    let convex = if dx * (nb.x - na.x) + dy * (nb.y - na.y) >= 0.0 { 1.0 } else { -1.0 };
    let sag = convex * 0.5 * dx.hypot(dy) * (0.25 * turn).tan() * 4.0 * t * (1.0 - t);
    let (mx, my) = (na.x + nb.x, na.y + nb.y);
    let m = mx.hypot(my).max(1e-12);
    Point2::new(a.x + dx * t + mx / m * sag, a.y + dy * t + my / m * sag)
}

fn piece_dist(w: Point2, pc: &Piece) -> f64 {
    let mut from = pc.start;
    let mut best = f64::INFINITY;
    for el in &pc.cut {
        let El::Arc { center, to, ccw } = *el;
        best = best.min(arc_dist(w, center, from, to, ccw));
        from = to;
    }
    best
}

fn arc_dist(w: Point2, c: Point2, from: Point2, to: Point2, ccw: bool) -> f64 {
    let ang = |p: Point2| (p.y - c.y).atan2(p.x - c.x);
    let (a, b) = if ccw { (ang(from), ang(to)) } else { (ang(to), ang(from)) };
    let tau = std::f64::consts::TAU;
    if (ang(w) - a).rem_euclid(tau) <= (b - a).rem_euclid(tau) {
        (dist(w, c) - dist(c, to)).abs()
    } else {
        dist(w, from).min(dist(w, to))
    }
}

fn seg_dist(p: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, along(a, Point2::new(dx, dy), t))
}

#[cfg(test)]
#[path = "trochoid_reach_tests.rs"]
mod tests;
