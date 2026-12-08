//! The property form's sizes from the theme in force (#2067): the label
//! column, the compact control width, the gaps of groups and grids, a
//! group body's inset and the page and action button height. Each reads
//! the live table and clamps it again, as every draw site does, so a
//! hostile value can never collapse a control.
//! Provenance: our own layout metrics over our own theme tokens; no
//! HSMWorks material.

use egui::Margin;

use crate::egui_app::theme::{self, clamp};

/// The label column's minimum width when the pane has room.
#[must_use]
pub fn label_w() -> f32 {
    clamp::range(theme::current().form_label_w, clamp::FORM_LABEL_W)
}

/// A compact control's width (combos, numbers).
#[must_use]
pub fn ctrl_w() -> f32 {
    clamp::range(theme::current().form_ctrl_w, clamp::FORM_CTRL_W)
}

/// Space between two groups.
#[must_use]
pub fn group_gap() -> f32 {
    clamp::range(theme::current().form_group_gap, clamp::SPACING)
}

/// The vertical gap between two rows of a property grid.
#[must_use]
pub fn grid_gap_y() -> f32 {
    clamp::range(theme::current().form_grid_gap_y, clamp::SPACING)
}

/// A group body's inner margin: the inset at the left and at the bottom.
#[must_use]
pub fn group_inset() -> Margin {
    // The SPACING window (0 to 32) fits an i8.
    let inset = clamp::range(theme::current().form_group_inset, clamp::SPACING).round() as i8;
    Margin { left: inset, right: 0, top: 0, bottom: inset }
}

/// The height of a page button and of an action bar button.
#[must_use]
pub fn button_h() -> f32 {
    clamp::range(theme::current().button_h, clamp::CONTROL_H)
}
