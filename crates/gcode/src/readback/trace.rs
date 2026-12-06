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

/// The motion-group G word (normalised, `G081` gives `"81"`) in force on 1-based `line`: the last one
/// on that line or on the nearest line before it. `None` when no line up to 100,000 back has one.
pub(crate) fn active_motion(lines: &[&str], line: usize) -> Option<String> {
    const MOTION: [&str; 22] = [
        "0", "1", "2", "3", "33", "33.1", "38.2", "38.3", "38.4", "38.5", "73", "74", "76", "80", "81", "82", "83",
        "84", "85", "86", "87", "88",
    ];
    let lowest = line.saturating_sub(100_000).max(1);
    (lowest..=line).rev().find_map(|l| {
        let code = without_comments(lines.get(l.checked_sub(1)?)?);
        g_words(&code).into_iter().rev().find(|w| MOTION.contains(&w.as_str()) || w == "89" || w == "84.2" || w == "84.3")
    })
}

/// The G words of `code` in order, without leading zeros (`G01` gives `"1"`, `G84.2` gives `"84.2"`).
fn g_words(code: &str) -> Vec<String> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].eq_ignore_ascii_case(&b'G') {
            let start = i + 1;
            let mut end = start;
            while end < b.len() && (b[end].is_ascii_digit() || b[end] == b'.') {
                end += 1;
            }
            if let Some(word) = code.get(start..end).filter(|w| !w.is_empty()) {
                let trimmed = word.trim_start_matches('0');
                let w = if trimmed.is_empty() || trimmed.starts_with('.') { format!("0{trimmed}") } else { trimmed.to_string() };
                out.push(w.trim_end_matches(".0").to_string());
            }
            i = end.max(start);
        } else {
            i += 1;
        }
    }
    out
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

    #[test]
    fn the_active_motion_word_is_modal() {
        let lines = ["G21", "G00 X0 (G81)", "G99 G081 X1 Z-1 R0 F50", "X2", "G80"];
        assert_eq!(active_motion(&lines, 4).as_deref(), Some("81"));
        assert_eq!(active_motion(&lines, 2).as_deref(), Some("0"));
        assert_eq!(active_motion(&lines, 5).as_deref(), Some("80"));
        assert_eq!(active_motion(&lines, 1), None);
    }
}
