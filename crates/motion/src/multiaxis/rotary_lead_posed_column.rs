//! The tool-column read of a rotary pass lead (#7479 slice A), moved out
//! of `rotary_lead_posed.rs` (400-line law) and made gap-free after the
//! counted review of head 015c1c653b.
//!
//! The column is the whole tool above each lead point, under the held
//! pose, as spans along the pose measured from the ball centre:
//! - the ball, from the centre out to the link cylinder (the Rotary
//!   Guided leads' column law, #6762);
//! - the flute, from the centre up to `flute_len - r`, at the tool's
//!   radius - the review found the span between the link cylinder and
//!   the shank unread, so a tilted lead could pass a feature below the
//!   link cylinder through the upper flute;
//! - each shank band (`Cutter::shank_bands`) and each holder band
//!   (`Cutter::holder_bands`) at its own radius over its own span;
//! - every stretch between 0 and the top of the highest span that no span
//!   covers (a drawn neck or body whose bands do not meet) at the larger
//!   radius of the spans on either side of it, which can only refuse more.
//!
//! Every radius is grown by the stock to leave `s` (the `rotary_leave`
//! keep-out's law). [`uncovered`] is the gap law the pins assert.
//!
//! Provenance: the tool stack (flute, shank, holder) of public tooling
//! catalogues; our own composition.

use crate::geometry::Point3;
use camcraft_sim::verify::Cutter;

use super::{add, pt, scale, seg_clearance, Plan, TOUCH};

#[cfg(test)]
#[path = "rotary_lead_posed_column_tests.rs"]
mod tests;

/// One span of the column: `(from, to)` along the pose above the ball
/// centre, its radius, its name in the notes.
pub(super) type Span = ((f64, f64), f64, &'static str);

/// The column's spans for a ball of radius `r` read grown by `s`, the
/// tool `cutter`, and the ball's own reach `ball_top` above the centre
/// (the link cylinder's height over the lead point, at least 0).
pub(super) fn spans(r: f64, s: f64, cutter: &Cutter, ball_top: f64) -> Vec<Span> {
    let named = |w: &'static str| move |(at, rad, len): (f64, f64, f64)| ((at - r, at - r + len), rad + s, w);
    let mut out: Vec<Span> = vec![((0.0, ball_top.max(0.0)), r + s, "ball")];
    let flute_r = cutter.radius.max(r) + s;
    out.push(((0.0, (cutter.flute_len - r).max(0.0)), flute_r, "flute"));
    out.extend(cutter.shank_bands().into_iter().map(named("shank")));
    out.extend(cutter.holder_bands().into_iter().map(named("holder")));
    out.retain(|&((a, b), rad, _)| rad.is_finite() && rad > 0.0 && a.is_finite() && b.is_finite() && b >= a);
    closed(out)
}

/// `spans` with each stretch no span covers filled, at the larger radius
/// of the spans that meet it from below and from above.
pub(super) fn closed(mut spans: Vec<Span>) -> Vec<Span> {
    let mut fill = Vec::new();
    for (a, b) in uncovered(&spans) {
        let below = spans.iter().filter(|s| (s.0.1 - a).abs() <= 1e-9).map(|s| s.1).fold(0.0, f64::max);
        let above = spans.iter().filter(|s| (s.0.0 - b).abs() <= 1e-9).map(|s| s.1).fold(0.0, f64::max);
        fill.push(((a, b), below.max(above), "body"));
    }
    spans.extend(fill);
    spans
}

/// The stretches of `[0, top]` that no span of `spans` covers, `top` the
/// highest span end. Empty is the gap-free column.
pub(super) fn uncovered(spans: &[Span]) -> Vec<(f64, f64)> {
    let mut iv: Vec<(f64, f64)> = spans.iter().map(|s| s.0).collect();
    iv.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut gaps = Vec::new();
    let mut reach = 0.0f64;
    for (a, b) in iv {
        if a > reach + 1e-9 {
            gaps.push((reach, a));
        }
        reach = reach.max(b);
    }
    gaps
}

impl Plan<'_> {
    /// The tool-column read of a lead: at each point of `pts`, under the
    /// held `pose`, each span of [`spans`] keeps its radius, less the
    /// oracle's float allowance, off the part. A lead stands beside the
    /// plunge's own column, where a face that overhangs it meets the
    /// flute, shank or holder, not the ball. At `join`, the pass's
    /// station, a span may come as near as it stands there.
    pub(super) fn column(&self, pts: &[Point3], pose: [f64; 3], top: Point3, join: Point3) -> Result<(), String> {
        let (facets, bx) = self.model;
        let (up, hop) = (pt(pose), self.rho(top));
        let read = |q: Point3, (a, b): (f64, f64), need: f64| {
            seg_clearance(add(q, scale(up, a)), add(q, scale(up, b)), facets, bx, need + 1e-6)
        };
        for &q in pts {
            let rho = self.rho(q);
            for (span, rad, what) in spans(self.r, self.g - self.r, self.cutter, hop - rho) {
                let mut need = rad - TOUCH;
                let own = if q == join { read(join, span, need) } else { f64::NAN };
                if own.is_finite() {
                    need = need.min(own - 1e-9);
                }
                let got = read(q, span, need);
                if got.is_nan() || got < need {
                    return Err(format!(
                        "the tool's {what} above it comes {:.4} mm from the part at R {rho:.3} mm, inside its \
                         {rad:.3} mm radius - a face overhangs the lead{}",
                        got.max(0.0),
                        self.grown.replacen("ball", what, 1)
                    ));
                }
            }
        }
        Ok(())
    }
}
