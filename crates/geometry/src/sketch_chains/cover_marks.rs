//! Which open pieces the first reading (`cover`) takes as marks on a part and as no side of an outline
//! round it (#9580): the centre
//! lines of a part, and all that is drawn inside a closed chain. Two crossed centre lines that end
//! past the rim cover most directions from a point of the rim, as an outline does.
//!
//! - A piece that lies inside a closed chain is not round that chain.
//! - A straight line that enters the chain is a mark when none of its ends is a corner: an end
//!   near the end of a piece with a different direction. The middle of the chain is no corner,
//!   because the lines of a centre mark can meet there. A side of an outline that a hole breaks
//!   through has its corners, so it stays a side.
//!
//! The first version of these limits read the size and the middle of the box round the chain, and a box
//! changes when the drawing is turned. Here a limit holds for the box at each angle, so the answer is
//! the same at each angle and no piece is a mark that was none before.
//!
//! Provenance: our own reading of plane geometry (crossing number, segment intersection:
//! textbook material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::ring::{along, bounds, off};
use super::{Budget, ChainError, ClosedChain, SketchChainRef};
use crate::drawing::Entity2D;
use crate::geo2d::Point2;
use std::f64::consts::{FRAC_PI_2, SQRT_2, TAU};

/// Two ends within this part of the length of a line make a corner.
const CORNER: f64 = 0.25;
/// A line enters a chain when it goes this deep into it, as a part of the size of the chain.
const DEEP: f64 = 0.01;
/// A line is the centre line of a part when it passes the middle this near, as a part of the
/// size of the part.
const MIDDLE: f64 = 0.05;
/// The angles in a quarter turn at which the box round a chain is read.
const ANGLES: u32 = 18;
/// How many points stand on a circle for each one of the first reading.
const CLOSER: usize = 8;

/// A closed chain as a polygon, with its box.
pub(super) struct Rim {
    pub pts: Vec<Point2>,
    pub lo: Point2,
    pub hi: Point2,
    /// The longest side that its box has at an angle.
    across: f64,
    /// The middles that its box has at each angle.
    middles: Vec<Point2>,
    /// The centre of a chain that is drawn as one circle.
    center: Option<Point2>,
}

impl Rim {
    pub fn of(chain: &ClosedChain) -> Rim {
        let pts = SketchChainRef::Closed(chain).sample(0.1);
        let (lo, hi) = bounds(&pts);
        let (mut across, mut middles) = (0.0f64, vec![along(lo, hi, 0.5)]);
        // From a point of the chain, so that a place far from the origin loses no digits.
        let from = pts.first().copied().unwrap_or(lo);
        for k in 0..ANGLES {
            let (sin, cos) = (FRAC_PI_2 * f64::from(k) / f64::from(ANGLES)).sin_cos();
            let mut middle = from;
            for u in [Point2::new(cos, sin), Point2::new(-sin, cos)] {
                let far = (f64::INFINITY, f64::NEG_INFINITY);
                let (low, high) = pts.iter().fold(far, |(low, high), &p| {
                    let t = dot(sub(p, from), u);
                    (low.min(t), high.max(t))
                });
                across = across.max(high - low);
                let half = 0.5 * (low + high);
                middle = Point2::new(middle.x + half * u.x, middle.y + half * u.y);
            }
            middles.push(middle);
        }
        Rim {
            pts,
            lo,
            hi,
            across,
            middles,
            center: chain
                .segments
                .iter()
                .find_map(|segment| match segment.curve {
                    Entity2D::Circle { center, .. } => Some(center),
                    _ => None,
                }),
        }
    }

    /// Points of the rim that stand in one place on the drawing at each angle of it, and how many of them
    /// there are for each of `pts`. The points of a circle start at its axis, so here they start in the
    /// direction `to`, and they are closer.
    pub fn fixed(&self, to: Point2) -> (Vec<Point2>, usize) {
        let (Some(center), Some(&first)) = (self.center, self.pts.first()) else {
            return (self.pts.clone(), 1);
        };
        let (radius, count) = (dist(first, center), CLOSER * self.pts.len());
        let from = sub(to, center);
        let from = from.y.atan2(from.x);
        let at = |k: usize| {
            let (sin, cos) = (from + TAU * k as f64 / count as f64).sin_cos();
            Point2::new(center.x + radius * cos, center.y + radius * sin)
        };
        ((0..count).map(at).collect(), CLOSER)
    }

    /// The most that the diagonal of the box can be at any angle: each side of a box is at most as
    /// long as the two farthest points stand apart.
    fn widest(&self) -> f64 {
        self.across * SQRT_2
    }

    /// Whether each middle that the box has at some angle is near. `far` says how far a middle is.
    fn is_middle(&self, far: impl Fn(Point2) -> f64) -> bool {
        self.middles
            .iter()
            .all(|&middle| far(middle) <= MIDDLE * self.across)
    }

    fn sides(&self) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        let next = self.pts.iter().cycle().skip(1);
        self.pts.iter().zip(next).map(|(&a, &b)| (a, b))
    }

    fn contains(&self, p: Point2) -> bool {
        self.sides().fold(false, |inside, (a, b)| {
            let over =
                (a.y > p.y) != (b.y > p.y) && a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) > p.x;
            inside ^ over
        })
    }

    /// Where the line from `a` to `b` crosses the rim, as parts of its length.
    fn cuts(&self, a: Point2, b: Point2) -> Vec<f64> {
        let u = sub(b, a);
        let at = |(c, d): (Point2, Point2)| {
            let (v, w) = (sub(d, c), sub(c, a));
            let turn = cross(u, v);
            // Parallel lines do not cross.
            if turn == 0.0 {
                return None;
            }
            let (s, t) = (cross(w, v) / turn, cross(w, u) / turn);
            ((0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t)).then_some(s)
        };
        self.sides().filter_map(at).collect()
    }

    /// Whether the line from `a` to `b` goes into the rim, and not only along its rim.
    fn is_entered(&self, a: Point2, b: Point2) -> bool {
        let mut parts = self.cuts(a, b);
        parts.extend([0.0, 1.0]);
        parts.sort_by(f64::total_cmp);
        let deep = |p: Point2| {
            self.sides()
                .all(|(c, d)| off(p, c, d) > DEEP * self.widest())
        };
        parts.windows(2).any(|w| {
            let middle = along(a, b, 0.5 * (w[0] + w[1]));
            self.contains(middle) && deep(middle)
        })
    }
}

/// Broken pieces, each with its straight steps.
#[derive(Default)]
pub(super) struct Pieces {
    pub all: Vec<Piece>,
    /// Each step, with the number of its piece.
    pub steps: Vec<(usize, Point2, Point2)>,
}

impl Pieces {
    /// For each piece: whether it is a mark on the part `rim`, seen from its own rim.
    pub fn marks_on(&self, rim: &Rim, budget: &mut Budget) -> Result<Vec<bool>, ChainError> {
        let mut out = self.inside(rim, budget)?;
        // The lines of a centre mark can meet in the middle.
        let meets = |end: Point2| rim.is_middle(|middle| dist(end, middle));
        for (i, mark) in out.iter_mut().enumerate() {
            *mark = *mark
                || self.line_at(i, rim, budget)?.is_some_and(|(a, b)| {
                    let no_corner = |&end: &Point2| meets(end) || !self.is_corner(i, end);
                    rim.is_entered(a, b) && [a, b].iter().all(no_corner)
                });
        }
        Ok(out)
    }

    /// Adds to `out` the marks of the part `rim`, for a chain that stands outside of it: all that
    /// is inside, and a centre line that goes through.
    pub fn add_marks_of(
        &self,
        rim: &Rim,
        out: &mut [bool],
        budget: &mut Budget,
    ) -> Result<(), ChainError> {
        let inside = self.inside(rim, budget)?;
        for ((i, mark), inside) in out.iter_mut().enumerate().zip(inside) {
            if *mark || inside {
                *mark = true;
                continue;
            }
            *mark = self.line_at(i, rim, budget)?.is_some_and(|(a, b)| {
                let free = |&end: &Point2| !rim.contains(end) && !self.is_corner(i, end);
                rim.is_middle(|middle| off(middle, a, b))
                    && rim.is_entered(a, b)
                    && [a, b].iter().all(free)
            });
        }
        Ok(())
    }

    /// Whether all pieces are straight lines from one point, as a centre mark is that is drawn
    /// from the middle. Such lines go round nothing.
    pub fn is_star(&self, tol: f64) -> bool {
        let Some(first) = self.all.first() else {
            return false;
        };
        [first.a, first.b].iter().any(|&middle| {
            self.all.iter().all(|p| {
                p.shape == Shape::Line && dist(p.a, middle).min(dist(p.b, middle)) <= 2.0 * tol
            })
        })
    }

    /// The ends of the piece `i` when it is a line whose box meets the box of `rim`. The work to
    /// read the rim and the ends of all pieces for it is counted here.
    fn line_at(
        &self,
        i: usize,
        rim: &Rim,
        budget: &mut Budget,
    ) -> Result<Option<(Point2, Point2)>, ChainError> {
        budget.spend(1)?;
        let Some(piece) = self.all.get(i).filter(|p| p.shape == Shape::Line) else {
            return Ok(None);
        };
        let (lo, hi) = piece.bounds();
        if lo.x >= rim.hi.x || hi.x <= rim.lo.x || lo.y >= rim.hi.y || hi.y <= rim.lo.y {
            return Ok(None);
        }
        budget.spend(rim.pts.len() + self.all.len())?;
        Ok(Some((piece.a, piece.b)))
    }

    /// For each piece: whether all of it is inside `rim`.
    fn inside(&self, rim: &Rim, budget: &mut Budget) -> Result<Vec<bool>, ChainError> {
        let boxed = |p: &Piece| {
            let (lo, hi) = p.bounds();
            lo.x > rim.lo.x && lo.y > rim.lo.y && hi.x < rim.hi.x && hi.y < rim.hi.y
        };
        budget.spend(self.steps.len())?;
        let mut out: Vec<bool> = self.all.iter().map(boxed).collect();
        for &(i, a, b) in &self.steps {
            if let Some(inside) = out.get_mut(i)
                && *inside
            {
                budget.spend(rim.pts.len())?;
                *inside = rim.contains(a) && rim.contains(b) && rim.cuts(a, b).is_empty();
            }
        }
        Ok(out)
    }

    /// Whether the end `at` of the line `i` stands near the end of a piece that does not go on
    /// along the same line.
    fn is_corner(&self, i: usize, at: Point2) -> bool {
        let Some(own) = self.all.get(i) else {
            return false;
        };
        let u = sub(own.b, own.a);
        // The margin is for the rounding of a drawing that stands exactly on the limit.
        let near = CORNER * dist(own.a, own.b) + 1e-6;
        // The next dash of one centre line, drawn as a line of its own.
        let goes_on = |p: &Piece| {
            let on = |q: Point2| cross(u, sub(q, own.a)).abs() <= 0.01 * dot(u, u);
            p.shape == Shape::Line && on(p.a) && on(p.b)
        };
        self.all
            .iter()
            .enumerate()
            .any(|(j, p)| j != i && dist(p.a, at).min(dist(p.b, at)) <= near && !goes_on(p))
    }
}
