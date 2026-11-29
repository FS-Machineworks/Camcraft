//! #3933 (maintainer decision of 2026-11-29): a break of the kernel's
//! Offset rings spiral marks the operation incomplete. The load stage
//! gives an incomplete verdict with one named gap for each break
//! (`SPIRAL_BREAK`). #4715: the 2D Pocket on the kernel keeps the path of
//! that level and names the gap in a held note (reason, place, Z level);
//! its warning `PlanIncomplete` holds the post. A spiral without a break
//! stays complete and has no such warning.

use super::fixture::{pocket_params, rect, region};
use super::k6_pocket::closed;
use camcraft_motion::geo2d::{Point2, Region};
use camcraft_motion::machining2d::{KERNEL_POCKET_NOT_AS_ASKED, KERNEL_POCKET_NOTE, PassStart, PocketStrategy, plan_incomplete_warning, pocket_on_kernel, read_held};
use camcraft_motion::verify::{IncompleteCause, Warning};
use camcraft_motion::pathkernel::load::SPIRAL_BREAK;

/// A T-shaped pocket (bar 60 x 20, stem 20 x 30): at the load 0.25 one
/// revolution of its spiral cannot stay in its band, so the spiral breaks
/// once (read on this tree: one break at (35.499, 4.502)).
fn t_pocket() -> Region {
    let p = |x, y| Point2::new(x, y);
    region(vec![vec![p(0.0, 0.0), p(60.0, 0.0), p(60.0, 20.0), p(40.0, 20.0), p(40.0, 50.0), p(20.0, 50.0), p(20.0, 20.0), p(0.0, 20.0)]])
}

#[test]
fn k3_a_spiral_break_marks_the_pocket_incomplete_with_its_reason() {
    let p = pocket_params(PocketStrategy::OffsetRings);
    let path = pocket_on_kernel(&t_pocket(), &p, &[], &closed(PassStart::Inside)).unwrap_or_else(|e| panic!("a spiral break keeps its path (#4715): {e}"));
    assert!(!path.moves.is_empty(), "the path is shown");
    let held: Vec<&String> = path.notes.iter().filter(|n| n.starts_with(KERNEL_POCKET_NOT_AS_ASKED)).collect();
    assert_eq!(held.len(), 1, "one held level: {:?}", path.notes);
    let (gaps, x, y, why, level_z) = read_held(held[0]).unwrap_or_else(|| panic!("the held note reads back: {}", held[0]));
    assert_eq!(why, SPIRAL_BREAK, "the break reason is named");
    assert!(gaps >= 1 && (x - 35.499).abs() < 1e-3 && (y - 4.502).abs() < 1e-3, "the place is named: {}", held[0]);
    assert!(held[0].ends_with("at Z -2.000") && (level_z + 2.0).abs() < 1e-9, "the level is named: {}", held[0]);
    let w = plan_incomplete_warning(&path).unwrap_or_else(|| panic!("the warning: {:?}", path.notes));
    assert!(matches!(w, Warning::PlanIncomplete { cause: IncompleteCause::SpiralBreak, z_mm, .. } if (z_mm + 2.0).abs() < 1e-9), "{w:?}");
    assert!(w.blocks_post(), "an incomplete operation is held at the post");
}

#[test]
fn k3_a_spiral_without_a_break_stays_complete() {
    let p = pocket_params(PocketStrategy::OffsetRings);
    let square = region(vec![rect(-20.0, -20.0, 20.0, 20.0)]);
    let path = pocket_on_kernel(&square, &p, &[], &closed(PassStart::Inside)).unwrap_or_else(|e| panic!("the square spiral is complete: {e}"));
    assert!(path.notes.iter().any(|n| n == KERNEL_POCKET_NOTE));
    assert!(path.notes.iter().any(|n| n.starts_with("offset spiral:")), "the spiral was planned: {:?}", path.notes);
    assert!(!path.notes.iter().any(|n| n.contains(SPIRAL_BREAK)), "no break: {:?}", path.notes);
    assert!(!path.moves.is_empty());
    assert_eq!(plan_incomplete_warning(&path), None, "a complete spiral is not held");
}
