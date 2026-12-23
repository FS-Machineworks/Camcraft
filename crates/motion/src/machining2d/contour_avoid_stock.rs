//! #8397: stock a clipped contour has already opened, so a later piece
//! does not feed more than one stepdown into a place the level above
//! left standing.
//! Provenance: the axial check of issue #8397 (a height grid 0.05 mm
//! inside the tool radius); no vendor material consulted.

use crate::geo2d::Point2;

/// The axial check reads the disc this far inside the tool radius. A
/// graze at exactly the radius leaves that ring of stock standing.
pub(super) const OPEN_INSET: f64 = 0.05;

/// Tool-center polylines already cut, each with the Z it reached.
pub(super) type Opened = Vec<(Vec<Point2>, f64)>;

pub(super) fn remember(opened: &mut Opened, paths: &[Vec<Point2>], z: f64) {
    if !z.is_finite() {
        return;
    }
    for path in paths {
        if path.len() >= 2 {
            opened.push((path.clone(), z));
        }
    }
}

fn dist2_seg(a: Point2, b: Point2, q: Point2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let ll = dx * dx + dy * dy;
    let t = if ll > 0.0 {
        (((q.x - a.x) * dx + (q.y - a.y) * dy) / ll).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = a.x + dx * t - q.x;
    let y = a.y + dy * t - q.y;
    x * x + y * y
}

fn near(poly: &[Point2], q: Point2, r2: f64) -> bool {
    if poly.len() < 2 {
        return poly.first().is_some_and(|p| {
            let (x, y) = (p.x - q.x, p.y - q.y);
            x * x + y * y <= r2
        });
    }
    poly.windows(2).any(|w| dist2_seg(w[0], w[1], q) <= r2)
}

/// Deepest Z a prior cut opened within `reach` of `q`, or `top`.
fn opened_at(opened: &Opened, top: f64, reach: f64, q: Point2) -> f64 {
    let r2 = reach * reach;
    let mut z = top;
    for (poly, pz) in opened {
        if *pz < z && near(poly, q, r2) {
            z = *pz;
        }
    }
    z
}

/// Z passes from the opened stock down to `target`, each at most one
/// `step` below the stock the pass before it leaves. One pass when
/// `target` is already within a step of every point on `paths`.
pub(super) fn stock_planes(
    opened: &Opened,
    top: f64,
    step: f64,
    reach: f64,
    paths: &[Vec<Point2>],
    target: f64,
) -> Vec<f64> {
    if !(step > 0.0 && step.is_finite() && target.is_finite() && top.is_finite()) {
        return vec![target];
    }
    let reach = if reach.is_finite() {
        reach.max(0.0)
    } else {
        0.0
    };
    let mut sim = opened.clone();
    let mut out = Vec::new();
    for _ in 0..64 {
        let mut floor = f64::NEG_INFINITY;
        let mut any = false;
        for path in paths {
            for q in path {
                if q.x.is_finite() && q.y.is_finite() {
                    any = true;
                    floor = floor.max(opened_at(&sim, top, reach, *q) - step);
                }
            }
        }
        if !any || !floor.is_finite() {
            out.push(target);
            break;
        }
        let z = if floor <= target + 1e-6 {
            target
        } else {
            floor
        };
        out.push(z);
        if z <= target + 1e-9 {
            break;
        }
        remember(&mut sim, paths, z);
    }
    if out.last().is_none_or(|z| *z > target + 1e-9) {
        out.push(target);
    }
    out
}
