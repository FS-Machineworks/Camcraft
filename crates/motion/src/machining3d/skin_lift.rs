//! Provenance: our own design (#5680) - a vertical link beside a wall an earlier operation left stock on runs at feed through that stock, from the shop rule "never rapid through stock"; no vendor material consulted.
//!
//! A 3D Pocket whose Top stands below a wall's top, after an operation
//! that left more stock on that wall than this one keeps, ends its passes
//! with the cutter's edge inside the skin ahead
//! ([`camcraft_sim::verify::LeaveLaw`]). A straight rapid up (or down)
//! there drags the edge through that metal. Each such rapid becomes a feed
//! through the skin and a rapid above it: the same line, the same end
//! points, only the stretch in metal at feed. The skin's top is the part
//! top plus the leave ahead, or the rest grid's highest column near the
//! axis (stock no operation ahead faced), whichever is higher.

use camcraft_sim::verify::{LeaveLaw, prior_surface};

use crate::cl::{Move, MoveKind, Toolpath};
use crate::geo2d::Point2;
use crate::geometry::{Point3, Triangle};
use crate::stock_sim::Columns;

/// How far above the skin the feed stretch ends before the rapid takes over.
pub const SKIN_CLEAR: f64 = 1.0;

/// The path's note when any link was fed through the skin.
pub const SKIN_FED: &str = "vertical links beside a wall an earlier operation left stock on run at the plunge feed through that stock";

/// Rewrite every vertical rapid of `path` that runs through the skin of
/// `law` as a feed (`feed`, mm/min) through it and a rapid above it.
/// `mask` is the rest grid ahead; without one the skin's top reads
/// `stock_top`. Returns the number of rapids rewritten. A path that
/// carries move-indexed records (cycles, compensation spans, probes,
/// thread cycles, edge breaks) is left as it is - verify's skin law then
/// convicts what it finds.
pub fn feed_through_skin(
    path: &mut Toolpath,
    facets: &[Triangle],
    law: &LeaveLaw,
    mask: Option<&Columns<'_>>,
    stock_top: f64,
    feed: f64,
) -> usize {
    if !(feed.is_finite() && feed > 0.0)
        || !path.cycles.is_empty()
        || !path.comps.is_empty()
        || !path.probes.is_empty()
        || !path.threads.is_empty()
        || !path.breaks.is_empty()
    {
        return 0;
    }
    const EPS: f64 = 1e-9;
    let mut out: Vec<Move> = Vec::with_capacity(path.moves.len());
    let mut fed = 0usize;
    for m in &path.moves {
        let vertical = m.kind == MoveKind::Rapid
            && m.arc.is_none()
            && (m.to.x - m.from.x).hypot(m.to.y - m.from.y) <= EPS
            && (m.to.z - m.from.z).abs() > EPS;
        let (lo, hi) = (m.from.z.min(m.to.z), m.from.z.max(m.to.z));
        let skin = if vertical { law.skin_top(facets, m.from.x, m.from.y, lo, hi) } else { None };
        let Some(skin) = skin else {
            out.push(*m);
            continue;
        };
        let reach = law.radius + law.prior_leave;
        let standing = match mask {
            Some(cols) => prior_surface(cols, Point2::new(m.from.x, m.from.y), reach).unwrap_or(stock_top),
            None => stock_top,
        };
        let top = skin.max(if standing.is_finite() { standing } else { skin }) + SKIN_CLEAR;
        let at = |z: f64| Point3::new(m.from.x, m.from.y, z);
        let split = top.min(hi);
        let fed_move = |a: f64, b: f64| Move { kind: MoveKind::Feed, from: at(a), to: at(b), feed: Some(feed), ..*m };
        let rapid_move = |a: f64, b: f64| Move { from: at(a), to: at(b), ..*m };
        if m.to.z > m.from.z {
            out.push(fed_move(lo, split));
            if hi > split + EPS {
                out.push(rapid_move(split, hi));
            }
        } else {
            if hi > split + EPS {
                out.push(rapid_move(hi, split));
            }
            out.push(fed_move(split, lo));
        }
        fed += 1;
    }
    if fed > 0 {
        path.moves = out;
        if !path.notes.iter().any(|n| n == SKIN_FED) {
            path.notes.push(SKIN_FED.to_string());
        }
    }
    fed
}

#[cfg(test)]
#[path = "skin_lift_tests.rs"]
mod skin_lift_tests;
