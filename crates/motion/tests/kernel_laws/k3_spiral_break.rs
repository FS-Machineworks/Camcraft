//! #3933 (maintainer decision of 2026-11-29): a break of the kernel's
//! Offset rings spiral marks the operation incomplete. The load stage
//! gives an incomplete verdict with one named gap for each break
//! (`SPIRAL_BREAK`), and the 2D Pocket on the kernel refuses the level as
//! incomplete with that reason and place, as it does for each incomplete
//! verdict: only a done verdict reaches the post. A spiral without a break
//! stays complete.

use super::fixture::{pocket_params, rect, region};
use super::k6_pocket::closed;
use camcraft_motion::geo2d::{Point2, Region};
use camcraft_motion::machining2d::{KERNEL_POCKET_NOT_AS_ASKED, KERNEL_POCKET_NOTE, PassStart, PocketStrategy, pocket_on_kernel};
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
    let e = pocket_on_kernel(&t_pocket(), &p, &[], &closed(PassStart::Inside)).expect_err("a spiral break is never posted as done");
    let msg = e.to_string();
    assert!(msg.contains(KERNEL_POCKET_NOT_AS_ASKED), "named incomplete: {msg}");
    assert!(msg.contains(SPIRAL_BREAK), "the break reason is named: {msg}");
    assert!(msg.contains("at Z -2.000"), "the level is named: {msg}");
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
}
