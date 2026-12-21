//! The height that `camcraft-sim check` knows (#7967): which moves of the
//! program feed along Z from a height that the run cannot know. The height
//! is not known before the first move, after a G28, G30 or G53 move in an
//! offset with no `--wcs`, and after a change to or from such an offset. It
//! is known again after a linear G0 or G1 line in G90 that states Z.
//! Provenance: RS-274/NGC (NISTIR 6556) for the modal words G90/G91, G2/G3,
//! G92 and the canned cycles; the bookkeeping is ours.

use super::program::{code, g_words, has_axis};

/// The modal state of the program text, and whether the height is known.
pub struct Heights<'a> {
    source: &'a [&'a str],
    /// The count of source lines that the modal state has read.
    read: usize,
    absolute: bool,
    arc: bool,
    cycle: bool,
    /// A G92 at a height that is not known: no later Z word gives the height.
    shifted: bool,
    unknown: bool,
}

impl<'a> Heights<'a> {
    /// The state before the first move: no height is known.
    #[must_use]
    pub fn new(source: &'a [&'a str]) -> Self {
        Self { source, read: 0, absolute: false, arc: false, cycle: false, shifted: false, unknown: true }
    }

    /// Read the modal words through NC `line`. `false`: the line is before
    /// one already read (a loop or a subprogram), so its state is not known.
    fn read_to(&mut self, line: usize) -> bool {
        if line < self.read {
            return false;
        }
        for l in self.source.iter().take(line).skip(self.read) {
            for g in g_words(l).into_iter().filter(|g| g.fract() == 0.0) {
                match g as i64 {
                    90 => self.absolute = true,
                    91 => self.absolute = false,
                    0 | 1 => self.arc = false,
                    2 | 3 => self.arc = true,
                    73 | 76 | 81..=89 => self.cycle = true,
                    80 => self.cycle = false,
                    92 => self.shifted |= self.unknown,
                    _ => {}
                }
            }
        }
        self.read = self.read.max(line);
        true
    }

    /// Take the next move, on NC `line`. `feed`: it is a linear feed.
    /// `start_lost`: its start is a point that the run cannot know; `lost`:
    /// its end is. Returns whether the move is a feed that can go along Z
    /// from a height that is not known.
    pub fn take(&mut self, line: usize, feed: bool, start_lost: bool, lost: bool) -> bool {
        self.unknown |= start_lost;
        let in_order = self.read_to(line);
        let here = self.source.get(line.wrapping_sub(1)).copied().unwrap_or_default();
        let reference = g_words(here).iter().any(|g| [28.0, 30.0, 53.0].contains(g));
        let z_word = has_axis(&code(here), 'Z');
        let blind = self.unknown && feed && (!in_order || z_word || self.cycle || reference);
        if lost {
            self.unknown = true;
        } else if in_order && z_word && self.absolute && !(self.arc || self.cycle || self.shifted || reference) {
            self.unknown = false;
        }
        blind
    }
}

#[cfg(test)]
mod tests {
    use super::Heights;

    /// The blind flag of each `(line, feed, start_lost, lost)` move of `text`.
    fn flags(text: &str, moves: &[(usize, bool, bool, bool)]) -> Vec<bool> {
        let source: Vec<&str> = text.lines().collect();
        let mut h = Heights::new(&source);
        moves.iter().map(|&(line, feed, start_lost, lost)| h.take(line, feed, start_lost, lost)).collect()
    }

    #[test]
    fn a_feed_along_z_is_blind_until_a_g90_line_states_z() {
        // The first feed has no known start; the rapid on line 3 states Z.
        let text = "G90\nG1 Z5. F300.\nG0 Z30.\nG1 Z8.\nG91 G28 Z0.\nG90\nG0 X10. Y0.\nG1 X20.\nG1 Z8.\nG1 Z5.\n";
        let moves = [
            (2, true, false, false),
            (3, false, false, false),
            (4, true, false, false),
            (5, false, false, true),
            (7, false, true, false),
            (8, true, false, false),
            (9, true, false, false),
            (10, true, false, false),
        ];
        // Line 8 is a level feed: it states no Z. Line 9 states Z, so line 10 is known.
        assert_eq!(flags(text, &moves), [true, false, false, false, false, false, true, false]);
    }

    #[test]
    fn a_z_word_in_g91_a_cycle_or_after_a_blind_g92_does_not_give_the_height() {
        assert_eq!(flags("G91\nG1 Z-5.\nG1 Z-5.\n", &[(2, true, false, false), (3, true, false, false)]), [true, true]);
        let cycle = "G90\nG81 X0. Y0. Z-5. R2. F100.\nG80\nG1 Z-6.\nG1 Z-7.\n";
        assert_eq!(flags(cycle, &[(2, true, false, false), (4, true, false, false), (5, true, false, false)]), [true, true, false]);
        let shifted = "G90\nG92 Z0.\nG1 Z-5.\nG1 Z-6.\n";
        assert_eq!(flags(shifted, &[(3, true, false, false), (4, true, false, false)]), [true, true]);
        // A line before one already read: its modal state is not known.
        assert_eq!(flags("G90\nG0 Z5.\nG1 X1.\n", &[(3, true, false, false), (2, true, false, false)]), [false, true]);
    }
}
