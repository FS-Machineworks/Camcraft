//! Rule `travel-limits`: every read move stays inside the stated stroke of each linear axis. End points and arc quarter points are judged (not chord points), with half an output step of slack at the stroke.
//! Provenance: clean-room, from RS-274/NGC (NISTIR 6556) G20/G21 output resolution and machine-tool handbook travel limits; arc extremes from circle geometry; CamCraft's own read-back contract (plan of #5761).

use camcraft_cl::cl::MoveKind;

use super::check::Cancelled;
use super::flatten::{arc_extremes, to_arr, Unit};
use super::report::{Finding, RuleId};
use super::space::Ctx;
use super::trace::{without_comments, ReadMove};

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

/// Which axes of the read position are known. At the program start and after a machine-frame
/// rapid an axis is unknown until a line writes it: the reader's value there is an assumed
/// reference, not a program coordinate.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Known {
    axes: [bool; 3],
}

impl Known {
    /// Step over read move `r` (source line `src`): the axes known before and after it.
    pub fn step(&mut self, r: &ReadMove, src: &str) -> ([bool; 3], [bool; 3]) {
        let before = self.axes;
        if r.machine_frame {
            self.axes = [false; 3];
        } else {
            let code = without_comments(src);
            for (a, letter) in AXES.iter().enumerate() {
                if code.chars().any(|c| c.eq_ignore_ascii_case(letter)) {
                    self.axes[a] = true;
                }
            }
        }
        (before, self.axes)
    }
}

/// The source line of 1-based `line`, or an empty text.
pub(crate) fn src_line<'a>(lines: &[&'a str], line: usize) -> &'a str {
    line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("")
}

/// `Some(reason)` when the stated travel cannot be judged: no axis is stated, or a stated axis is not a range.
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
pub(crate) fn rules_travel(
    ctx: &Ctx<'_>,
    travel: &[Option<(f64, f64)>; 3],
    slack: f64,
    out: &mut Vec<Finding>,
) -> Result<(), Cancelled> {
    let mut known = Known::default();
    let total = ctx.trace.moves.len();
    for (ti, r) in ctx.trace.moves.iter().enumerate() {
        if ti % 4096 == 0 && (ctx.cancel)() {
            return Err(Cancelled { done: ti, total });
        }
        let (before, after) = known.step(r, src_line(ctx.lines, r.line));
        if r.machine_frame {
            continue;
        }
        let Some(m) = ctx.trace.mv(ctx.prog, r) else { continue };
        let mut points = vec![(to_arr(m.to), after)];
        if m.arc.is_some() && m.kind != MoveKind::Rapid && !r.start_unknown && before.iter().all(|k| *k) {
            points.extend(arc_extremes(m).into_iter().map(|p| (p, [true; 3])));
        }
        if let Some(what) = points.iter().find_map(|(p, k)| outside(*p, *k, travel, slack)) {
            out.push(ctx.finding(RuleId::TravelLimits, r.line, &what));
        }
    }
    Ok(())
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
