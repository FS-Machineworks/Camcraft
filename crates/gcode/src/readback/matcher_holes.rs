//! Rule `plan-match`, part two: hole motion of the planned cycles (judged by column and lowest Z, not by peck count), and the compare of tool and work offset for each section and operation.
//! Provenance: clean-room, from RS-274/NGC (NISTIR 6556) canned cycles G81-G89 and tool and work-offset semantics (T/M6, G54-G59); machine-tool handbook drilling practice.

use std::collections::HashSet;

use camcraft_cl::cl::{CycleKind, Move};

use super::matcher::MatchOut;
use super::report::RuleId;
use super::space::{window_end, Ctx, Space};
use super::trace::{active_motion, ReadMove};
use crate::types::ParsedSection;

/// The hole motion found for each planned cycle, in the order of `Space::holes`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Holes {
    /// The lowest Z cut in the hole.
    pub low: Vec<Option<f64>>,
    /// The line of the last hole move.
    pub line: Vec<Option<usize>>,
}

pub(crate) struct HoleWalk {
    cursor: usize,
    holes: Holes,
    compared: HashSet<(usize, usize)>,
}

impl HoleWalk {
    pub fn new(space: &Space<'_>) -> Self {
        let n = space.holes.len();
        HoleWalk { cursor: 0, holes: Holes { low: vec![None; n], line: vec![None; n] }, compared: HashSet::new() }
    }

    pub fn done(self) -> Holes {
        self.holes
    }

    /// A cut of op `op` was matched: the holes of earlier ops are behind.
    pub fn enter_op(&mut self, space: &Space<'_>, op: usize) {
        if let Some(&first) = space.first_hole.get(op) {
            self.cursor = self.cursor.max(first);
        }
    }

    /// A read cutting move that is vertical at the XY of one of the next planned cycles, with its top at
    /// or below that cycle's start height, is hole motion of that cycle. Returns the cycle's op.
    /// A hole cut deeper than the planned bottom is a finding.
    pub fn hole_motion(&mut self, ctx: &mut Ctx<'_>, space: &Space<'_>, m: &Move, r: &ReadMove, out: &mut MatchOut) -> Option<usize> {
        if m.arc.is_some() {
            return None;
        }
        let (a, b) = (m.from, m.to);
        if !r.start_unknown && (b.x - a.x).hypot(b.y - a.y) > ctx.tol {
            return None;
        }
        let (top, low) = if r.start_unknown { (b.z, b.z) } else { (a.z.max(b.z), a.z.min(b.z)) };
        let n = space.holes.len();
        if self.cursor >= n {
            return None;
        }
        let tol = ctx.tol;
        let found = (self.cursor..=window_end(self.cursor, n)).find(|&k| {
            ctx.work = ctx.work.saturating_add(1);
            let Some(h) = space.holes.get(k) else { return false };
            let Some(op) = space.op(h.op) else { return false };
            let Some(c) = op.cycles.get(h.ci) else { return false };
            (b.x - c.xy[0]).hypot(b.y - c.xy[1]) <= tol && top <= c.r_z.max(op.clearance_z) + tol
        })?;
        self.cursor = found;
        let h = space.holes.get(found)?;
        let op = space.op(h.op)?;
        let c = op.cycles.get(h.ci)?;
        let slot = self.holes.low.get_mut(found)?;
        let first = slot.is_none();
        *slot = Some(slot.map_or(low, |z| z.min(low)));
        if first {
            compare_cycle(ctx, c.kind, &op.name, r.line, out);
        }
        if let Some(l) = self.holes.line.get_mut(found) {
            *l = Some(r.line);
        }
        if low < c.bottom_z - tol {
            let what = format!("drills to Z{low:.3}; the plan's hole bottom is Z{:.3} ({})", c.bottom_z, op.name);
            out.findings.push(ctx.finding(RuleId::PlanMatch, r.line, &what));
        }
        Some(h.op)
    }

    /// Compare the tool and the work offset of `section` with op `op`, once for each pair.
    pub fn compare_unit(
        &mut self,
        ctx: &Ctx<'_>,
        space: &Space<'_>,
        section: Option<&ParsedSection>,
        r: &ReadMove,
        op: usize,
        out: &mut MatchOut,
    ) {
        if !self.compared.insert((r.sec, op)) {
            return;
        }
        let (Some(s), Some(plan)) = (section, space.op(op)) else { return };
        match s.tool_number {
            None => {
                out.unjudged.get_or_insert_with(|| format!("line {}: the program states no tool for this cut", r.line.max(1)));
            }
            Some(t) if t != plan.tool_number => {
                let what = format!("cuts with T{t}; the plan's tool is T{} ({})", plan.tool_number, plan.name);
                out.findings.push(ctx.finding(RuleId::PlanMatch, r.line, &what));
            }
            Some(_) => {}
        }
        match space.ops.get(op).and_then(|o| o.length_offset) {
            None => {
                out.unjudged.get_or_insert_with(|| format!("line {}: the plan states no tool length offset", r.line.max(1)));
            }
            Some(h) if s.length_offset != Some(h) => {
                let read = s.length_offset.map_or_else(|| "no tool length offset (G43 H)".to_string(), |x| format!("H{x}"));
                let what = format!("cuts with {read}; the plan's length offset is H{h} ({})", plan.name);
                out.findings.push(ctx.finding(RuleId::PlanMatch, r.line, &what));
            }
            Some(_) => {}
        }
        if let Some(w) = plan.work_offset {
            let read = s.work_offset.number();
            if read != w {
                let what = format!(
                    "cuts in G{}; the plan's work offset is G{} ({})",
                    u32::from(read).saturating_add(53),
                    u32::from(w).saturating_add(53),
                    plan.name
                );
                out.findings.push(ctx.finding(RuleId::PlanMatch, r.line, &what));
            }
        }
    }
}

/// The canned-cycle words that write a planned cycle kind (RS-274/NGC and ISO 6983 canned cycles).
fn cycle_words(kind: CycleKind) -> &'static [&'static str] {
    match kind {
        CycleKind::Spot | CycleKind::Drill => &["81", "82"],
        CycleKind::Peck => &["73"],
        CycleKind::Deep => &["83"],
        CycleKind::Tap | CycleKind::FloatingTap => &["84", "74", "84.2", "84.3", "33.1"],
        CycleKind::Bore => &["86"],
        CycleKind::BackBore => &["85", "87", "89"],
        CycleKind::Ream => &["85"],
        CycleKind::FineBore => &["76"],
    }
}

/// A hole written as a canned cycle must use a word of its planned kind. A hole written as plain
/// moves (G00-G03) is judged by its motion only.
fn compare_cycle(ctx: &Ctx<'_>, kind: CycleKind, op: &str, line: usize, out: &mut MatchOut) {
    let Some(word) = active_motion(ctx.lines, line) else { return };
    if ["0", "1", "2", "3"].contains(&word.as_str()) {
        return;
    }
    let allowed = cycle_words(kind);
    if !allowed.contains(&word.as_str()) {
        let list = allowed.iter().map(|w| format!("G{w}")).collect::<Vec<_>>().join(" or ");
        let what = format!("drills with G{word}; the plan's cycle is {kind:?} ({list}) ({op})");
        out.findings.push(ctx.finding(RuleId::PlanMatch, line, &what));
    }
}
