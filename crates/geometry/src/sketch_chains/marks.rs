//! Which broken pieces are marks on a part and no side of an outline round it (#9580): the centre
//! lines of a part, and all that is drawn inside a closed chain. Two crossed centre lines that end
//! past the rim cover most directions from a point of the rim, as an outline does.
//!
//! - A piece that lies inside a closed chain is not round that chain.
//! - A straight line that enters the chain is a mark when none of its ends is a corner: an end
//!   near the end of a piece with a different direction. The middle of the chain is no corner,
//!   because the lines of a centre mark can meet there. A side of an outline that a hole breaks
//!   through has its corners, so it stays a side.
//! - For the other chains of the drawing, a line through the middle of a part is its centre line
//!   when it can be no side of an outline (#9675): a second line of the same mark crosses it there,
//!   or no other piece ends within the length of the line. A line that ends near the rim of the
//!   part can have parallel lines beside it, as the centre lines of a row of slots.
//!   A circle on the middle of a side of a broken outline thus takes no side away.
//! - Lines from one point are a centre mark only when each has a like line on the other side of
//!   the point. Two sides that meet in a corner have none (#9675).
//!
//! Provenance: our own reading of plane geometry (crossing number, segment intersection:
//! textbook material); no vendor material.

use super::curve::{Piece, Shape, cross, dist, dot, sub};
use super::{Budget, ChainError, ClosedChain, SketchChainRef};
use crate::geo2d::Point2;

/// Two ends within this part of the length of a line make a corner.
const CORNER: f64 = 0.25;
/// A line enters a chain when it goes this deep into it, as a part of the size of the chain.
const DEEP: f64 = 0.01;
/// A line is the centre line of a part when it passes the middle this near, as a part of the
/// size of the part.
const MIDDLE: f64 = 0.05;
/// A line through the middle of a part that ends this near its rim can have parallel lines beside
/// it, as a part of the size of the part.
const SHORT: f64 = 0.25;
/// Two lines of one mark have like lengths when the longer one is at most this many times as long.
const LIKE: f64 = 2.0;
/// The largest cosine between two lines that cross as the lines of a mark do, and the largest sine
/// between two parallel ones.
const SQUARE: f64 = 0.1;

/// A closed chain as a polygon, with its box.
pub(super) struct Ring {
    pub pts: Vec<Point2>,
    pub lo: Point2,
    pub hi: Point2,
}

impl Ring {
    pub fn of(chain: &ClosedChain) -> Ring {
        let pts = SketchChainRef::Closed(chain).sample(0.1);
        let far = f64::INFINITY;
        let (mut lo, mut hi) = (Point2::new(far, far), Point2::new(-far, -far));
        for p in &pts {
            lo = Point2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = Point2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        Ring { pts, lo, hi }
    }

    fn size(&self) -> f64 {
        dist(self.lo, self.hi)
    }

    fn middle(&self) -> Point2 {
        along(self.lo, self.hi, 0.5)
    }

    fn sides(&self) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        let next = self.pts.iter().cycle().skip(1);
        self.pts.iter().zip(next).map(|(&a, &b)| (a, b))
    }

    pub fn contains(&self, p: Point2) -> bool {
        self.sides().fold(false, |inside, (a, b)| {
            let over =
                (a.y > p.y) != (b.y > p.y) && a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) > p.x;
            inside ^ over
        })
    }

    /// Whether `p` stands within `reach` of the rim.
    pub fn is_near(&self, p: Point2, reach: f64) -> bool {
        self.sides().any(|(a, b)| off(p, a, b) <= reach)
    }

    /// The distance from the rim to the end of the line that stands farther from it.
    fn overhang(&self, (a, b): (Point2, Point2)) -> f64 {
        let from = |p: Point2| {
            self.sides()
                .map(|(c, d)| off(p, c, d))
                .fold(f64::INFINITY, f64::min)
        };
        from(a).max(from(b))
    }

    /// Whether the line goes through the middle of the ring.
    fn is_halved(&self, (a, b): (Point2, Point2)) -> bool {
        off(self.middle(), a, b) <= MIDDLE * self.size() && self.is_entered(a, b)
    }

    /// Where the line from `a` to `b` crosses the ring, as parts of its length.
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

    /// Whether the line from `a` to `b` goes into the ring, and not only along its rim.
    fn is_entered(&self, a: Point2, b: Point2) -> bool {
        let mut parts = self.cuts(a, b);
        parts.extend([0.0, 1.0]);
        parts.sort_by(f64::total_cmp);
        let deep = |p: Point2| self.sides().all(|(c, d)| off(p, c, d) > DEEP * self.size());
        parts.windows(2).any(|w| {
            let middle = along(a, b, 0.5 * (w[0] + w[1]));
            self.contains(middle) && deep(middle)
        })
    }
}

pub(super) fn along(a: Point2, b: Point2, part: f64) -> Point2 {
    Point2::new(a.x + part * (b.x - a.x), a.y + part * (b.y - a.y))
}

/// The distance from `p` to the segment from `a` to `b`.
fn off(p: Point2, a: Point2, b: Point2) -> f64 {
    let (u, v) = (sub(b, a), sub(p, a));
    let square = dot(u, u);
    let part = if square > 0.0 {
        (dot(u, v) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, along(a, b, part))
}

/// Broken pieces, each with its straight steps.
#[derive(Default)]
pub(super) struct Pieces {
    pub all: Vec<Piece>,
    /// Each step, with the number of its piece.
    pub steps: Vec<(usize, Point2, Point2)>,
}

impl Pieces {
    /// For each piece: whether it is a mark on the part `ring`, seen from its own rim.
    pub fn marks_on(&self, ring: &Ring, budget: &mut Budget) -> Result<Vec<bool>, ChainError> {
        let mut out = self.inside(ring, budget)?;
        // The lines of a centre mark can meet in the middle.
        let meets = |end: Point2| dist(end, ring.middle()) <= MIDDLE * ring.size();
        for (i, mark) in out.iter_mut().enumerate() {
            *mark = *mark
                || self.line_at(i, ring, budget)?.is_some_and(|(a, b)| {
                    let no_corner = |&end: &Point2| meets(end) || !self.is_corner(i, end);
                    ring.is_entered(a, b) && [a, b].iter().all(no_corner)
                });
        }
        Ok(out)
    }

    /// Adds to `out` the marks of the part `ring`, for a chain that stands outside of it: all that
    /// is inside, and a centre line that goes through.
    pub fn add_marks_of(
        &self,
        ring: &Ring,
        out: &mut [bool],
        budget: &mut Budget,
    ) -> Result<(), ChainError> {
        let inside = self.inside(ring, budget)?;
        for (mark, inside) in out.iter_mut().zip(inside) {
            *mark |= inside;
        }
        self.add_centre_lines_of(ring, out, budget)
    }

    /// Adds to `out` the centre lines of the part `ring`.
    pub fn add_centre_lines_of(
        &self,
        ring: &Ring,
        out: &mut [bool],
        budget: &mut Budget,
    ) -> Result<(), ChainError> {
        for (i, mark) in out.iter_mut().enumerate() {
            if *mark {
                continue;
            }
            let Some(line) = self.line_at(i, ring, budget)? else {
                continue;
            };
            let free = |&end: &Point2| !ring.contains(end) && !self.is_corner(i, end);
            *mark = ring.is_halved(line)
                && [line.0, line.1].iter().all(free)
                && self.is_no_side(i, line, ring, budget)?;
        }
        Ok(())
    }

    /// Whether the line `i`, which goes through the middle of `ring`, can be no side of a broken
    /// outline that the ring stands on.
    fn is_no_side(
        &self,
        i: usize,
        line: (Point2, Point2),
        ring: &Ring,
        budget: &mut Budget,
    ) -> Result<bool, ChainError> {
        let over = ring.overhang(line);
        let short = over <= SHORT * ring.size();
        let (u, length) = (sub(line.1, line.0), dist(line.0, line.1));
        let (mut crossed, mut shorter, mut alone) = (false, false, true);
        for (j, p) in self.all.iter().enumerate() {
            if j == i {
                continue;
            }
            let v = sub(p.b, p.a);
            let long = dist(p.a, p.b);
            let straight = p.shape == Shape::Line;
            let square = straight && dot(u, v).abs() <= SQUARE * length * long;
            let same = straight && self.goes_on(i, p);
            if square || same {
                budget.spend(ring.pts.len())?;
                if ring.is_halved((p.a, p.b)) {
                    // The own line of the part beside a side of an outline.
                    shorter |= same && long < length;
                    let outside = !ring.contains(p.a) && !ring.contains(p.b);
                    crossed |= square && outside && over <= LIKE * ring.overhang((p.a, p.b));
                    continue;
                }
            }
            let near = |end: Point2| dist(p.a, end).min(dist(p.b, end)) <= length.max(long);
            let beside = short && straight && cross(u, v).abs() <= SQUARE * length * long;
            alone &= same || beside || !(near(line.0) || near(line.1));
        }
        Ok(alone || (crossed && !shorter))
    }

    /// Whether all pieces are straight lines from one point, each with a like line on the other
    /// side of the point, as a centre mark is that is drawn from the middle. Such lines go round
    /// nothing.
    pub fn is_star(&self, tol: f64) -> bool {
        let Some(first) = self.all.first() else {
            return false;
        };
        // The way from the middle to the far end of each line.
        let arms = |middle: Point2| -> Option<Vec<Point2>> {
            let arm = |p: &Piece| {
                let (a, b) = (dist(p.a, middle), dist(p.b, middle));
                let far = if a > b { p.a } else { p.b };
                (p.shape == Shape::Line && a.min(b) <= 2.0 * tol).then(|| sub(far, middle))
            };
            self.all.iter().map(arm).collect()
        };
        let like = |u: Point2, v: Point2| {
            let (p, q) = (dot(u, u).sqrt(), dot(v, v).sqrt());
            dot(u, v) < 0.0 && cross(u, v).abs() <= 0.01 * p * q && p.max(q) <= LIKE * p.min(q)
        };
        [first.a, first.b].iter().any(|&middle| {
            // More lines than this are no centre mark.
            arms(middle).is_some_and(|arms| {
                arms.len() <= 16 && arms.iter().all(|&u| arms.iter().any(|&v| like(u, v)))
            })
        })
    }

    /// The ends of the piece `i` when it is a line whose box meets the box of `ring`. The work to
    /// read the ring and the ends of all pieces for it is counted here.
    fn line_at(
        &self,
        i: usize,
        ring: &Ring,
        budget: &mut Budget,
    ) -> Result<Option<(Point2, Point2)>, ChainError> {
        budget.spend(1)?;
        let Some(piece) = self.all.get(i).filter(|p| p.shape == Shape::Line) else {
            return Ok(None);
        };
        let (lo, hi) = piece.bounds();
        if lo.x >= ring.hi.x || hi.x <= ring.lo.x || lo.y >= ring.hi.y || hi.y <= ring.lo.y {
            return Ok(None);
        }
        budget.spend(ring.pts.len() + self.all.len())?;
        Ok(Some((piece.a, piece.b)))
    }

    /// For each piece: whether all of it is inside `ring`.
    fn inside(&self, ring: &Ring, budget: &mut Budget) -> Result<Vec<bool>, ChainError> {
        let boxed = |p: &Piece| {
            let (lo, hi) = p.bounds();
            lo.x > ring.lo.x && lo.y > ring.lo.y && hi.x < ring.hi.x && hi.y < ring.hi.y
        };
        budget.spend(self.steps.len())?;
        let mut out: Vec<bool> = self.all.iter().map(boxed).collect();
        for &(i, a, b) in &self.steps {
            if let Some(inside) = out.get_mut(i)
                && *inside
            {
                budget.spend(ring.pts.len())?;
                *inside = ring.contains(a) && ring.contains(b) && ring.cuts(a, b).is_empty();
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
        let near = CORNER * dist(own.a, own.b);
        self.all
            .iter()
            .enumerate()
            .any(|(j, p)| j != i && dist(p.a, at).min(dist(p.b, at)) <= near && !self.goes_on(i, p))
    }

    /// Whether `p` lies on the straight line of the piece `i`, as the next dash of a centre line
    /// that is drawn as a line of its own.
    fn goes_on(&self, i: usize, p: &Piece) -> bool {
        self.all.get(i).is_some_and(|own| {
            let u = sub(own.b, own.a);
            let on = |q: Point2| cross(u, sub(q, own.a)).abs() <= 0.01 * dot(u, u);
            p.shape == Shape::Line && on(p.a) && on(p.b)
        })
    }
}
