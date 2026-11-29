//! Unit pins of the spiral walk (#3933): a revolution that cannot stay in
//! its band breaks the spiral, and the break is recorded and named.

use super::{Node, SPIRAL_BREAK, Walk, chain, with_breaks};
use crate::Point2;
use crate::load::spiral_morph::densify;
use crate::verdict::Verdict;

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point2> {
    densify(&[Point2::new(x0, y0), Point2::new(x1, y0), Point2::new(x1, y1), Point2::new(x0, y1)], 0.25)
}

fn walk() -> Walk {
    Walk { fine: 0.25, breaks: Vec::new(), done: Vec::new(), cur: Vec::new(), core: Vec::new(), k: 0, at: None }
}

/// Three nested levels whose deepest one reaches past the level above it:
/// the revolution out of it leaves its band, so the spiral breaks once.
/// The next ring starts a cut of its own, and the spiral still ends on the
/// wall seam.
#[test]
fn a_revolution_out_of_its_band_breaks_the_spiral_and_is_recorded() {
    let nodes = vec![
        Node { level: 0, pts: rect(-10.0, -10.0, 10.0, 10.0), children: vec![1] },
        Node { level: 1, pts: rect(-3.0, -3.0, 3.0, 3.0), children: vec![2] },
        Node { level: 2, pts: rect(-1.0, -1.0, 5.0, 1.0), children: vec![] },
    ];
    let mut w = walk();
    let seam = chain(&nodes, 0, &mut w, 0).unwrap();
    w.cut();
    assert_eq!(w.breaks.len(), 1, "one break: {:?}", w.breaks);
    assert_eq!(w.done.len(), 2, "the break starts a new cut");
    let end = *w.done[1].pts.last().unwrap();
    assert!((end.x - nodes[0].pts[seam].x).hypot(end.y - nodes[0].pts[seam].y) < 1e-9, "the spiral ends on the wall seam");
}

/// Nested square levels: no break, one cut from the core to the wall.
#[test]
fn nested_levels_make_one_spiral_with_no_break() {
    let nodes = vec![
        Node { level: 0, pts: rect(-10.0, -10.0, 10.0, 10.0), children: vec![1] },
        Node { level: 1, pts: rect(-6.0, -6.0, 6.0, 6.0), children: vec![2] },
        Node { level: 2, pts: rect(-2.0, -2.0, 2.0, 2.0), children: vec![] },
    ];
    let mut w = walk();
    chain(&nodes, 0, &mut w, 0).unwrap();
    w.cut();
    assert!(w.breaks.is_empty() && w.done.len() == 1);
}

/// A break is named on the status line with its count and place; no
/// break adds no note; a refusal stays a refusal.
#[test]
fn a_break_is_named_on_the_status_line() {
    let named = with_breaks(Verdict::done(()), &[Point2::new(1.0, 2.0), Point2::new(3.0, 4.0)]).unwrap();
    let Verdict::Done { notes, .. } = named else { panic!("a done verdict stays done") };
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].text(), format!("offset spiral: 2 break(s), the first at (1.000, 2.000): {SPIRAL_BREAK}"));
    let Verdict::Done { notes, .. } = with_breaks(Verdict::done(()), &[]).unwrap() else { panic!() };
    assert!(notes.is_empty(), "no break, no note");
    let refused: Verdict<()> = Verdict::Refused(crate::verdict::Refusal::new(crate::verdict::Stage::Load, "x"));
    assert!(matches!(with_breaks(refused, &[Point2::new(1.0, 2.0)]).unwrap(), Verdict::Refused(_)));
}
