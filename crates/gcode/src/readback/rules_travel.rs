//! Rule `travel-limits`: every read move stays inside the stated stroke of each linear axis. End points and arc quarter points are judged (not chord points), with half an output step of slack at the stroke.
//! Provenance: clean-room, from RS-274/NGC (NISTIR 6556) G20/G21 output resolution and machine-tool handbook travel limits; arc extremes from circle geometry; CamCraft's own read-back contract (plan of #5761).

use camcraft_cl::cl::MoveKind;

use super::check::Cancelled;
use super::flatten::{arc_extremes, to_arr, Unit};
use super::report::{Finding, RuleId};
use super::space::Ctx;
use super::trace::{machine_frame_words, ReadMove};

/// Half an output step of a `G21` program (step 0.001 mm), mm.
pub const HALF_STEP_MM_METRIC: f64 = 0.0005;
/// Half an output step of a `G20` program (step 0.0001 in = 0.00254 mm), mm.
pub const HALF_STEP_MM_INCH: f64 = 0.00127;

/// Half an output step of a program in `unit`, mm: the rounding of one written coordinate.
#[must_use]
pub const fn half_step(unit: Unit) -> f64 {
    match unit {
        Unit::Millimeters => HALF_STEP_MM_METRIC,
        Unit::Inches => HALF_STEP_MM_INCH,
    }
}

const AXES: [char; 3] = ['X', 'Y', 'Z'];

/// Which axes of the read position are known. At the program start an axis is unknown until a
/// line writes it; a machine-frame rapid makes the axes it names unknown (all of them when it names
/// none, as a bare `G28`). The reader's value of an unknown axis is an assumed reference position,
/// not a program coordinate.
///
/// Every source line counts, not only the lines of read moves: a line that moves nothing (it
/// writes the position the tool is at) still states its axes.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Known {
    axes: [bool; 3],
    /// The last 1-based line stepped over.
    done: usize,
}

/// The known axes around one read move, and the axes its line writes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Step {
    pub before: [bool; 3],
    pub after: [bool; 3],
    pub written: [bool; 3],
}

impl Known {
    /// Step over read move `r`: first over the lines since the last step that read no move, then
    /// over the move's own line (once, for the first move of a line read as several).
    pub fn step(&mut self, r: &ReadMove, lines: &[&str]) -> Step {
        for line in self.done.saturating_add(1)..r.line {
            let src = src_line(lines, line);
            self.apply(written_axes(src), machine_frame_words(src));
        }
        let src = src_line(lines, r.line);
        let written = written_axes(src);
        let before = self.axes;
        if r.line > self.done {
            self.apply(written, r.machine_frame);
            self.done = r.line;
        }
        Step { before, after: self.axes, written }
    }

    fn apply(&mut self, written: [bool; 3], machine_frame: bool) {
        if machine_frame {
            let any = written.iter().any(|w| *w);
            for (k, w) in self.axes.iter_mut().zip(written) {
                if w || !any {
                    *k = false;
                }
            }
        } else {
            for (k, w) in self.axes.iter_mut().zip(written) {
                *k |= w;
            }
        }
    }
}

/// The X, Y and Z words of a source line, comments left out (`( ... )` and the rest after `;`).
fn written_axes(src: &str) -> [bool; 3] {
    let mut out = [false; 3];
    let mut depth = 0usize;
    for c in src.chars() {
        match c {
            ';' if depth == 0 => break,
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => {
                if let Some(slot) = AXES.iter().position(|l| l.eq_ignore_ascii_case(&c)).and_then(|a| out.get_mut(a)) {
                    *slot = true;
                }
            }
            _ => {}
        }
    }
    out
}

/// The source line of 1-based `line`, or an empty text.
pub(crate) fn src_line<'a>(lines: &[&'a str], line: usize) -> &'a str {
    line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("")
}

/// `Some(reason)` when the stated travel cannot be judged at all: no axis is stated, or a stated axis is not a range.
pub(crate) fn travel_unjudged(travel: &[Option<(f64, f64)>; 3]) -> Option<String> {
    if travel.iter().all(Option::is_none) {
        return Some("the machine states no travel".to_string());
    }
    for (a, t) in travel.iter().enumerate() {
        if let Some((lo, hi)) = t
            && !(lo.is_finite() && hi.is_finite() && lo <= hi)
        {
            let name = AXES.get(a).copied().unwrap_or('?');
            return Some(format!("the stated travel of {name} is not a range"));
        }
    }
    None
}

/// The walk of `travel-limits`. The caller has checked the travel with [`travel_unjudged`].
/// Returns `Some(reason)` when an axis was not judged: the machine states no stroke for it, or no
/// move of the program has a known value on it.
pub(crate) fn rules_travel(
    ctx: &Ctx<'_>,
    travel: &[Option<(f64, f64)>; 3],
    slack: f64,
    out: &mut Vec<Finding>,
) -> Result<Option<String>, Cancelled> {
    let mut known = Known::default();
    let mut judged = [false; 3];
    let total = ctx.trace.moves.len();
    for (ti, r) in ctx.trace.moves.iter().enumerate() {
        if ti % 4096 == 0 && (ctx.cancel)() {
            return Err(Cancelled { done: ti, total });
        }
        let st = known.step(r, ctx.lines);
        if r.machine_frame {
            continue;
        }
        let Some(m) = ctx.trace.mv(ctx.prog, r) else { continue };
        for (j, k) in judged.iter_mut().zip(st.after) {
            *j |= k;
        }
        let mut points = vec![(to_arr(m.to), st.after)];
        if m.arc.is_some() && m.kind != MoveKind::Rapid && st.before.iter().all(|k| *k) {
            points.extend(arc_extremes(m).into_iter().map(|p| (p, [true; 3])));
        }
        if let Some(what) = points.iter().find_map(|(p, k)| outside(*p, *k, travel, slack)) {
            out.push(ctx.finding(RuleId::TravelLimits, r.line, &what));
        }
    }
    let unjudged = (0..3).find_map(|a| {
        let name = AXES.get(a).copied().unwrap_or('?');
        match (travel.get(a).copied().flatten(), judged.get(a).copied().unwrap_or(false)) {
            (None, _) => Some(format!("the machine states no travel for {name}")),
            (Some(_), false) => Some(format!("no move of the program has a known {name}")),
            (Some(_), true) => None,
        }
    });
    Ok(unjudged)
}

/// The message of the first known axis of `p` that lies past its stroke widened by `slack`.
fn outside(p: [f64; 3], known: [bool; 3], travel: &[Option<(f64, f64)>; 3], slack: f64) -> Option<String> {
    (0..3).find_map(|a| {
        let (lo, hi) = (*travel.get(a)?)?;
        let v = *p.get(a)?;
        let k = *known.get(a)?;
        let name = AXES.get(a).copied().unwrap_or('?');
        (k && (!v.is_finite() || v < lo - slack || v > hi + slack))
            .then(|| format!("{name}{v:.4} is past the {name} stroke {lo:.4}..{hi:.4}"))
    })
}
