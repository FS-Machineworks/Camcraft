//! The trace of a parsed program: for each read move its line, its section and two flags (machine-frame rapid, unknown start), and the program's unit word.
//! Provenance: clean-room, from RS-274/NGC (NISTIR 6556) and ISO 6983 word syntax: G28/G30 reference return, G53 machine coordinates, G20/G21 units.

use camcraft_cl::cl::{Move, MoveKind};

use super::flatten::Unit;
use crate::types::ParsedProgram;

/// One read move, without a copy of the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReadMove {
    pub sec: usize,
    pub idx: usize,
    /// 1-based program line.
    pub line: usize,
    /// A rapid on a line with a whole `G28`, `G30` or `G53` word: judged by no rule.
    pub machine_frame: bool,
    /// The first move of the program, or the move after a machine-frame rapid: judged at its end only.
    pub start_unknown: bool,
}

pub(crate) struct Trace {
    pub moves: Vec<ReadMove>,
    /// The first `G20` or `G21` word of the program and its 1-based line.
    pub unit: Option<(Unit, usize)>,
}

impl Trace {
    pub fn mv<'p>(&self, prog: &'p ParsedProgram, r: &ReadMove) -> Option<&'p Move> {
        prog.sections.get(r.sec).and_then(|s| s.toolpath.moves.get(r.idx))
    }

    /// The read move cuts: it is not a rapid and not a machine-frame move.
    pub fn cuts(&self, prog: &ParsedProgram, r: &ReadMove) -> bool {
        !r.machine_frame && self.mv(prog, r).is_some_and(|m| m.kind != MoveKind::Rapid)
    }
}

/// The trace of `prog`, whose source text is split into `lines` (index 0 is line 1).
pub(crate) fn trace(prog: &ParsedProgram, lines: &[&str]) -> Trace {
    let mut moves = Vec::new();
    let mut after_machine = true;
    for (sec, s) in prog.sections.iter().enumerate() {
        for (idx, m) in s.toolpath.moves.iter().enumerate() {
            let line = s.move_lines.get(idx).copied().unwrap_or(0);
            let src = line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
            let machine_frame = m.kind == MoveKind::Rapid && machine_frame_words(src);
            moves.push(ReadMove { sec, idx, line, machine_frame, start_unknown: after_machine });
            after_machine = machine_frame;
        }
    }
    let unit = lines.iter().enumerate().find_map(|(i, l)| {
        let code = without_comments(l);
        if has_whole_g(&code, 21) {
            Some((Unit::Millimeters, i.saturating_add(1)))
        } else if has_whole_g(&code, 20) {
            Some((Unit::Inches, i.saturating_add(1)))
        } else {
            None
        }
    });
    Trace { moves, unit }
}

/// The source line, with its comments removed, has a whole `G28`, `G30` or `G53` word.
/// A word is whole when the next character is not a digit and not a decimal point:
/// `G53` is not `G530`, `G28` is not `G28.1`, and `G053` is `G53`.
#[must_use]
pub fn machine_frame_words(source_line: &str) -> bool {
    let code = without_comments(source_line);
    [28, 30, 53].iter().any(|&n| has_whole_g(&code, n))
}

/// The line without `( ... )` comments and without the rest after `;`.
pub(crate) fn without_comments(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut depth = 0usize;
    for c in line.chars() {
        match c {
            ';' if depth == 0 => break,
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// `code` has the whole word `G<n>` (leading zeros allowed).
fn has_whole_g(code: &str, n: u32) -> bool {
    let b = code.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].eq_ignore_ascii_case(&b'G') {
            let start = i + 1;
            let mut end = start;
            while end < b.len() && b[end].is_ascii_digit() {
                end += 1;
            }
            let whole = end > start && b.get(end) != Some(&b'.');
            if whole && code.get(start..end).and_then(|d| d.parse::<u32>().ok()) == Some(n) {
                return true;
            }
            i = end.max(start);
        } else {
            i += 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_are_not_words() {
        assert!(!machine_frame_words("G00 X0 (G53 IN A COMMENT)"));
        assert!(!machine_frame_words("G00 X0 ; G28"));
        assert!(machine_frame_words("g0 g053 z0"));
    }
}
