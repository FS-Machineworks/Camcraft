//! Which open lines have a corner with another open piece (#9675). One rule for all of them: an end is
//! free only when nothing else of an outline is within the gap. Another end, the body of another piece
//! and a piece that ends on the body of the line are all the same here, and each end of each piece of
//! the line is asked, not only its two outer ones: a side in two pieces has its notch between them.
//!
//! What stands on the same straight line makes no corner: it is a dash, or the other half of a side.
//!
//! Two lines that go through each other make no corner at that place either. Sides of an outline do not
//! do that. So near the place where two lines cross, the rule asks if both of them pass it:
//!
//! - in one piece that goes on past the gap to both sides; or
//! - with a gap between two dashes that is not wider than the gap of a corner, and the place is in the
//!   middle of it. Between two arms of a window the place is at the end of the gap.
//!
//! The two lines of a small centre mark end nearer to each other's body than that. When two pieces cross
//! in the middle of both, only their ends are read against each other.
//!
//! Provenance: our own reading of plane geometry (distance from a point to a segment, intersection of
//! two lines, sweep over sorted boxes: textbook material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::line::Line;
use super::ring::{along, off};
use super::stroke::{Stroke, steps};
use super::{Budget, ChainError};
use crate::geo2d::Point2;

/// Two pieces within this distance (mm) can be a corner of an outline.
pub(super) const NEAR: f64 = 3.0;
/// The place where two dashed lines cross is this near to the middle of the gap of each, as a part of
/// the gap.
const MIDDLE: f64 = 0.1;

/// For each of `lines`: whether it has a corner. A dash has the corners of its whole line.
pub(super) fn corners(
    strokes: &[Stroke],
    lines: &[Line],
    tol: f64,
    work: &mut Budget,
) -> Result<Vec<bool>, ChainError> {
    // The whole line of each stroke, and the parts of each line that are drawn.
    let mut whole: Vec<Option<usize>> = vec![None; strokes.len()];
    let mut drawn: Vec<Vec<(f64, f64)>> = vec![Vec::new(); lines.len()];
    for (l, line) in lines.iter().enumerate().filter(|(_, line)| line.is_whole) {
        for &i in &line.of {
            let (Some(slot), Some(stroke), Some(drawn)) =
                (whole.get_mut(i), strokes.get(i), drawn.get_mut(l))
            else {
                continue;
            };
            *slot = Some(l);
            let (s, t) = (at(line, stroke.piece.a), at(line, stroke.piece.b));
            drawn.push((s.min(t), s.max(t)));
        }
    }
    drawn
        .iter_mut()
        .for_each(|parts| parts.sort_by(|p, q| p.0.total_cmp(&q.0)));

    let mut boxes: Vec<(usize, (Point2, Point2))> = strokes
        .iter()
        .enumerate()
        .map(|(i, stroke)| (i, stroke.piece.bounds()))
        .collect();
    boxes.sort_by(|p, q| p.1.0.x.total_cmp(&q.1.0.x));
    let mut has_corner = vec![false; lines.len()];
    for (k, &(i, (lo, hi))) in boxes.iter().enumerate() {
        for &(j, (from, to)) in boxes.iter().skip(k + 1) {
            work.spend(1)?;
            if from.x > hi.x + NEAR {
                break;
            }
            let of = [i, j].map(|i| whole.get(i).copied().flatten());
            if from.y > hi.y + NEAR || to.y < lo.y - NEAR || of == [None, None] {
                continue;
            }
            let (Some(p), Some(q)) = (strokes.get(i), strokes.get(j)) else {
                continue;
            };
            let line = |l: Option<usize>| l.and_then(|l| lines.get(l).zip(drawn.get(l)));
            let (p, q) = ((&p.piece, line(of[0])), (&q.piece, line(of[1])));
            if is_corner(p, q, tol, work)? {
                for l in of.into_iter().flatten() {
                    if let Some(slot) = has_corner.get_mut(l) {
                        *slot = true;
                    }
                }
            }
        }
    }
    let of_whole = |line: &Line| {
        let l = line.of.first().and_then(|&i| *whole.get(i)?);
        l.and_then(|l| has_corner.get(l).copied()).unwrap_or(true)
    };
    Ok(lines.iter().map(of_whole).collect())
}

/// A piece, and the whole line that it is a part of with what is drawn of it.
type Part<'a> = (&'a Piece, Option<(&'a Line, &'a Vec<(f64, f64)>)>);

fn is_corner(
    (p, of_p): Part,
    (q, of_q): Part,
    tol: f64,
    work: &mut Budget,
) -> Result<bool, ChainError> {
    let on = |line: Option<(&Line, _)>, piece: &Piece| {
        line.is_some_and(|(line, _)| is_on(piece, line, tol))
    };
    if on(of_p, q) || on(of_q, p) {
        return Ok(false);
    }
    // The place where the two whole lines go through each other.
    let mut through = None;
    if let (Some((l, l_drawn)), Some((m, m_drawn))) = (of_p, of_q) {
        work.spend(l_drawn.len() + m_drawn.len())?;
        through = place((l.a, l.b), (m.a, m.b))
            .filter(|&x| passes(l_drawn, at(l, x)) && passes(m_drawn, at(m, x)));
    }
    let is_free = |end: Point2| through.is_some_and(|x| dist(end, x) <= NEAR);
    if is_middle_cross(p, q, tol) {
        let ends = [(p.a, q.a), (p.a, q.b), (p.b, q.a), (p.b, q.b)];
        return Ok(ends.iter().any(|&(e, f)| dist(e, f) <= NEAR));
    }
    let (of_p, of_q) = (steps(p), steps(q));
    work.spend(2 * (of_p.len() + of_q.len()))?;
    let near = |end: Point2, steps: &[(Point2, Point2)]| {
        !is_free(end) && steps.iter().any(|&(a, b)| off(end, a, b) <= NEAR)
    };
    Ok([p.a, p.b].iter().any(|&end| near(end, &of_q))
        || [q.a, q.b].iter().any(|&end| near(end, &of_p)))
}

/// How near an end of one of the two pieces stands to the other piece.
pub(super) fn apart(p: &Piece, q: &Piece) -> f64 {
    let from = |ends: [Point2; 2], piece: &Piece| {
        let steps = steps(piece);
        let all = ends
            .into_iter()
            .flat_map(|end| steps.iter().map(move |&(a, b)| off(end, a, b)));
        all.fold(f64::INFINITY, f64::min)
    };
    from([p.a, p.b], q).min(from([q.a, q.b], p))
}

/// Whether `piece` is a line on the straight line through `line`.
fn is_on(piece: &Piece, line: &Line, tol: f64) -> bool {
    piece.shape == Shape::Line && line.is_on(piece.a, tol) && line.is_on(piece.b, tol)
}

/// Where `p` stands along `line`, in millimetres from its first end.
fn at(line: &Line, p: Point2) -> f64 {
    dot(sub(p, line.a), sub(line.b, line.a)) / line.length()
}

/// Where the two segments cross.
fn place((a, b): (Point2, Point2), (c, d): (Point2, Point2)) -> Option<Point2> {
    let (u, v, w) = (sub(b, a), sub(d, c), sub(c, a));
    let turn = cross(u, v);
    let (s, t) = (cross(w, v) / turn, cross(w, u) / turn);
    ((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)).then(|| along(a, b, s))
}

/// Whether a line of which the sorted parts `drawn` are drawn goes on past the place `x` to both sides.
fn passes(drawn: &[(f64, f64)], x: f64) -> bool {
    let solid = |&(from, to): &(f64, f64)| x - from > NEAR && to - x > NEAR;
    let gap = |w: &[(f64, f64)]| {
        let &[(_, from), (to, _)] = w else {
            return false;
        };
        to - from <= NEAR && (x - 0.5 * (from + to)).abs() <= MIDDLE * (to - from)
    };
    drawn.iter().any(solid) || drawn.windows(2).any(gap)
}

/// Whether two straight pieces cross in the middle of both.
fn is_middle_cross(p: &Piece, q: &Piece, tol: f64) -> bool {
    let middle = |piece: &Piece| along(piece.a, piece.b, 0.5);
    p.shape == Shape::Line && q.shape == Shape::Line && dist(middle(p), middle(q)) <= 2.0 * tol
}
