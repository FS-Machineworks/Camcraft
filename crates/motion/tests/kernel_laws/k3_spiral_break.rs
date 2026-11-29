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

/// An E-shaped pocket (spine 20 x 60, three arms 30 long and 14 wide):
/// at the load 0.15 one revolution of its spiral cannot stay in its band,
/// so the spiral breaks once (read on this tree, #4714: one break at
/// (16.080, 30.000), where the middle arm leaves the spine). The T of
/// #3933 no longer breaks (#4714, `k3_spiral_shapes`).
fn e_pocket() -> Region {
    let p = |x, y| Point2::new(x, y);
    region(vec![vec![
        p(0.0, 0.0),
        p(50.0, 0.0),
        p(50.0, 14.0),
        p(20.0, 14.0),
        p(20.0, 23.0),
        p(50.0, 23.0),
        p(50.0, 37.0),
        p(20.0, 37.0),
        p(20.0, 46.0),
        p(50.0, 46.0),
        p(50.0, 60.0),
        p(0.0, 60.0),
    ]])
}

#[test]
fn k3_a_spiral_break_marks_the_pocket_incomplete_with_its_reason() {
    let mut p = pocket_params(PocketStrategy::OffsetRings);
    p.optimal_load = 0.15;
    let e = pocket_on_kernel(&e_pocket(), &p, &[], &closed(PassStart::Inside)).expect_err("a spiral break is never posted as done");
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
