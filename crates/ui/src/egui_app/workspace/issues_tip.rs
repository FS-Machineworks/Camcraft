//! The hover tooltip of the Issues pill (#6185, owner decision of #6176):
//! the pill counts the issues, and its tooltip says why, with the same
//! words that the Issues card shows for each row (`IssueRow::cause`), so a
//! reason never has a second text. The kit's status pill has no tooltip
//! of its own, so a hover-only overlay stands over the pill's rectangle.
//! It takes no click (the pill keeps them), it is a keyboard stop that
//! shows the tooltip on focus, and AccessKit carries the same text as the
//! overlay's description.
//! Provenance: our own code; no HSMWorks material involved.

use egui::{Id, Order, Rect, Sense};

use crate::egui_app::issues_card::rows::IssueRow;

/// The name of the overlay's AccessKit node.
pub(crate) const NAME: &str = "What the Issues pill counts";

/// The tooltip text: the cause of each row of the card, one to a line.
/// Empty when the card has no row.
pub(crate) fn text(rows: &[IssueRow]) -> String {
    rows.iter().map(|r| r.cause.as_str()).collect::<Vec<_>>().join("\n")
}

/// Stand over the pill (`pill` is its rectangle) with the tooltip `tip`.
pub(super) fn show(ctx: &egui::Context, pill: Rect, tip: &str) {
    if tip.is_empty() {
        return;
    }
    let id = Id::NULL.with("issues-pill-tip");
    egui::Area::new(id)
        .order(Order::Background)
        .fixed_pos(pill.min)
        .movable(false)
        .constrain(false)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            let r = ui.allocate_rect(pill, Sense::focusable_noninteractive());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, NAME));
            ctx.accesskit_node_builder(r.id, |node| {
                node.set_label(NAME);
                node.set_description(tip);
            });
            if r.has_focus() {
                egui::Tooltip::for_widget(&r).show(|ui| ui.label(tip));
            } else {
                r.on_hover_text(tip);
            }
        });
    // A click on the pill raises the kit's area: stay above it.
    ctx.move_to_top(egui::LayerId::new(Order::Background, id));
}
