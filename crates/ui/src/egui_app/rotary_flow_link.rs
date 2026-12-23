//! Rotary Flow's link style row (#5084, #5584), moved verbatim out of
//! `multiaxis_page.rs` by #6762 part 1b (the 400-line law). Its own
//! module since #8249 folded the lean/shift rows into `off_tip`.
//!
//! Provenance: our own UI over the operation parameter model; no
//! vendor material or text.

use super::fields::*;

/// Rotary Flow's link style row (#5084, #5584), moved verbatim out of
/// `multiaxis_page.rs` (the 400-line law).
pub(super) fn link_style_row(ui: &mut Ui, link_style: &mut camcraft_app::multiaxis::RotaryLinkStyle) {
    let mut link_idx = match link_style {
        camcraft_app::multiaxis::RotaryLinkStyle::Lift => 0,
        camcraft_app::multiaxis::RotaryLinkStyle::Spiral => 1,
        camcraft_app::multiaxis::RotaryLinkStyle::SpiralLap => 2,
    };
    let before_link = link_idx;
    prop_row(ui, "Link style", |ui| {
        combo(ui, "rf_linkstyle", &mut link_idx, &["Lift", "Spiral", "Spiral lap"])
    });
    if link_idx != before_link {
        *link_style = match link_idx {
            1 => camcraft_app::multiaxis::RotaryLinkStyle::Spiral,
            2 => camcraft_app::multiaxis::RotaryLinkStyle::SpiralLap,
            _ => camcraft_app::multiaxis::RotaryLinkStyle::Lift,
        };
    }
    hint(ui, "Lift: every pass retracts onto the link cylinder and steps over, as always. Spiral: the tool stays in the cut - on a full band (both edges closed loops within the stepover) one continuous spiral advances one stepover per revolution, entering on the first edge and leaving on the second; on an open pair one ramp on the band surface advances one stepover per lap, and where the surface cannot certify the crossing, the Lift hop stands. Spiral lap: the lap+link ramp kept selectable, even on a full band. Refused on a machine whose C travel is limited (no link to unwind the C at)");
}
