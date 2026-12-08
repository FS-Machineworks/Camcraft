//! The strip heights that several theme tokens add up to (moved unchanged out of `theme.rs` for the 400-line law, #2067).
//! Provenance: our own shell metrics; no HSMWorks material.

use super::Tokens;

/// The ribbon strip's height: the tab row, its gap, the cell box, the
/// caption gap, the caption row and the bottom gap, all from the theme
/// (88 at the built-in tables). A theme that grows a row grows the ribbon.
#[must_use]
pub const fn ribbon_h(t: &Tokens) -> f32 {
    t.ribbon_tab_h
        + t.ribbon_cell_top_gap
        + t.cell_h
        + t.ribbon_caption_gap
        + t.ribbon_caption_row_h
        + t.ribbon_bottom_gap
}

/// Bottom status strip height (px), tracking typography and controls (#2064).
#[must_use]
pub const fn status_h(t: &Tokens) -> f32 {
    let a = if t.control_height + 4.0 > t.status_h { t.control_height + 4.0 } else { t.status_h };
    if t.font_row * 1.3 + 4.0 > a { t.font_row * 1.3 + 4.0 } else { a }
}
