//! The draw-list port, graduated from the spike: ribbon cells as
//! Shape/Painter custom paint, not stock widgets. The browser rows left
//! for the SolidCraft kit's Browser (#5952, `browser_kit`).
//!
//! In the imgui shell these strips are one `get_window_draw_list()` call
//! per mark (ribbon.rs's `cell`, browser.rs's row loop): background rects,
//! glyphs and captions added as ink over invisible buttons. egui's answer
//! is the same division of labor - `Painter` + `Shape` for the ink,
//! `ui.interact` for the input - and this module is that port: what is
//! painted could not be done with a widget table, while every click is
//! still a real egui response with real hover/active state.
//!
//! The shapes are original marks (rectangle outlines, triangles, a
//! two-stroke eye), drawn from the geometry of what they name - not
//! adapted from any icon set, per AGENTS.md. Colours AND sizes are the
//! shared `Tokens` table (M6.1 A), so the painted strips and the widget
//! panes cannot drift apart on a retheme - or on a resize.
//!
//! Provenance: our own port, specced from imgui browser.rs/ribbon.rs
//! (our code) and the egui vendored sources.

use egui::text::{LayoutJob, TextWrapping};
use egui::{FontId, Pos2, Rect, Response, Stroke, TextFormat, Ui};

use super::theme::{Tokens, clamp};

/// The full-texel uv of an uploaded image.
pub(super) const UV_FULL: Rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));

/// The ribbon cell lives in its own module (#2752).
pub use super::ribbon_cell::cell;

/// Attach an AccessKit `MenuItem` node to a custom-painted dropdown row.
pub(super) fn menu_item(resp: &Response, label: &str, enabled: bool, checked: Option<bool>) {
    resp.widget_info(|| match checked {
        Some(on) => egui::WidgetInfo::selected(egui::Role::Button, enabled, on, label),
        None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, label),
    });
    resp.ctx
        .accesskit_node_builder(resp.id, |b| b.set_role(egui::accesskit::Role::MenuItem));
}

/// A group caption in its own row, its top at `row_top`, centred on
/// `mid_x`, dim ink. Painted only when it fits inside `width` (the
/// group's own span and its half of each divider gap): a caption wider than its group would run under the
/// neighbour's, so single-door groups - whose cell already names the
/// section - skip it (#948). Returns whether it was painted.
pub fn caption(
    ui: &Ui,
    mid_x: f32,
    width: f32,
    title: &str,
    strip: Rect,
    pal: &Tokens,
    row_top: f32,
) -> bool {
    let ink = pal.text_dim;
    let mut job = LayoutJob {
        wrap: TextWrapping::no_max_width(),
        ..LayoutJob::default()
    };
    job.append(
        &title.to_uppercase(),
        0.0,
        TextFormat::simple(FontId::proportional(clamp::range(pal.font_caption, clamp::FONT)), ink),
    );
    let galley = ui.painter().layout_job(job);
    if galley.size().x > width {
        return false;
    }
    let y = row_top.min(strip.bottom() - galley.size().y);
    ui.painter()
        .galley(Pos2::new(mid_x - galley.size().x * 0.5, y), galley, ink);
    true
}

/// A group divider: one vertical hairline, ink only.
pub fn divider(painter: &egui::Painter, x: f32, rect: Rect, pal: &Tokens) {
    painter.line_segment(
        [Pos2::new(x, rect.top() + 4.0), Pos2::new(x, rect.bottom() - 4.0)],
        Stroke::new(1.0, pal.border),
    );
}
