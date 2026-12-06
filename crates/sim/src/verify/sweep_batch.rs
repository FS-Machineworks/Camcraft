//! Law (c3) over one cut plane's samples (#5625) - the same reachable-set column as `sweep` (public G-code manuals' simultaneous linear and rotary blocks, behavior only), merged after every plane.

use super::rest::Steps;
use super::sweep::{Hidden, held_after, swing_hit};
use super::types::Warning;
use crate::cl::{MoveKind, Toolpath};
use crate::geo2d::Point2;

/// Sample half of one sweep, over one plane's columns. The backstop stays
/// off: a clean plane must not convict a move that another plane hits.
/// Part outranks stock, so a later plane can still raise a stock hit.
#[allow(clippy::too_many_arguments)]
pub(super) fn fold_sweep_samples(
    path: &Toolpath,
    bands: &[(f64, f64, f64)],
    r: f64,
    (gouge_tol, grow): (f64, f64),
    chord_tol: f64,
    samples: &[Point2],
    in_stock: &dyn Fn(Point2) -> bool,
    surface: &dyn Fn(Point2) -> Steps,
    part_at: &dyn Fn(Point2) -> bool,
    hit: &mut [Option<bool>],
) {
    let mut reach = std::collections::HashMap::new();
    let mut held = [0.0f64; 3];
    let no_hidden = |_: (Point2, Point2),
                     _: f64,
                     _: &dyn Fn() -> Vec<Point2>,
                     _: &super::hidden::Heights<'_>,
                     _: usize| false;
    for (i, m) in path.moves.iter().enumerate() {
        let next = held_after(m, held);
        if m.kind != MoveKind::Rapid
            && held != next
            && hit.get(i) != Some(&Some(true))
            && let Some(part) = swing_hit(
                m,
                i + 1,
                held,
                next,
                bands,
                r,
                (gouge_tol, grow),
                chord_tol,
                samples,
                &mut reach,
                in_stock,
                surface,
                part_at,
                &no_hidden,
                false,
            )
            && let Some(slot) = hit.get_mut(i)
        {
            *slot = Some(slot.unwrap_or(false) || part);
        }
        held = next;
    }
}

/// Sweep warnings once every plane has reported. A move law (c) convicted
/// for the part was never swept. A stock-only sweep on a move law (c)
/// already convicted is the same event and is dropped. The backstop runs
/// only where no plane's columns hit.
#[allow(clippy::too_many_arguments)]
pub(super) fn finish_sweep_hits(
    path: &Toolpath,
    bands: &[(f64, f64, f64)],
    r: f64,
    (gouge_tol, grow): (f64, f64),
    chord_tol: f64,
    shanked: &[usize],
    shanked_part: &[usize],
    hit: &[Option<bool>],
    in_stock: &dyn Fn(Point2) -> bool,
    surface: &dyn Fn(Point2) -> Steps,
    part_at: &dyn Fn(Point2) -> bool,
    hidden: &Hidden<'_>,
) -> Vec<Warning> {
    let mut warns = Vec::new();
    let mut held = [0.0f64; 3];
    let mut reach = std::collections::HashMap::new();
    for (i, m) in path.moves.iter().enumerate() {
        let next = held_after(m, held);
        if m.kind != MoveKind::Rapid && held != next && !shanked_part.contains(&i) {
            let mut part = hit.get(i).copied().flatten();
            if part.is_none() {
                part = swing_hit(
                    m,
                    i + 1,
                    held,
                    next,
                    bands,
                    r,
                    (gouge_tol, grow),
                    chord_tol,
                    &[],
                    &mut reach,
                    in_stock,
                    surface,
                    part_at,
                    hidden,
                    true,
                );
            }
            if let Some(part) = part
                && (part || !shanked.contains(&i))
            {
                warns.push(Warning::SweepHit { at: i, part });
            }
        }
        held = next;
    }
    warns
}
