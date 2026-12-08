//! #5955 (was #2257's `gen_overlay`): the progress card at the top centre
//! of the view while work runs - the kit's `progress_action` row (name,
//! meter, Cancel) for the running generation (#4444: the meter fills to
//! the job's percentage when its generator announced a step count, else
//! it stays empty and the words say the step count), and one for the
//! running import (the owner's feedback of 7 Dec 2026: a long import shows
//! its progress and a Cancel that changes nothing in the document). View
//! state only: it reads `State::gen_progress` and `State::import_progress`
//! and starts no work; the shell repaints on a timer while a job runs.
//! Provenance: our own glue over the SolidCraft kit's public
//! `progress_action` and toast surface; no HSMWorks material.

use egui::{Rect, Ui, UiBuilder, pos2, vec2};
use solidcraft_ui_kit::{Container, Surface, frame::Side, progress_action};

use crate::gen_worker::overlay_text;
use crate::state::State;

/// The generation's Cancel label (also what the behaviour tests read).
pub(crate) const CANCEL: &str = "Cancel generation";
/// The import's Cancel label.
pub(crate) const CANCEL_IMPORT: &str = "Cancel import";
/// The card's widest.
const MAX_WIDTH: f32 = 600.0;
/// The view's margin around the card.
const PAD: f32 = 12.0;

/// Paint the card at the top centre of `view`, if work runs, and return
/// its rect. A view too small for it shows none: the status says it.
pub(super) fn paint(ui: &mut Ui, view: Rect, state: &mut State) -> Option<Rect> {
    let generation = state.gen_progress();
    let import = state.import_progress();
    if generation.is_none() && import.is_none() {
        return None;
    }
    let width = (view.width() - 2.0 * PAD).min(MAX_WIDTH);
    if !view.is_finite() || width < 240.0 || view.height() < 4.0 * PAD {
        return None;
    }
    let room = Rect::from_min_size(pos2(view.center().x - width * 0.5, view.top() + PAD), vec2(width, view.height() - 2.0 * PAD));
    let t = solidcraft_theme::Tokens::get();
    // The kit's toast surface; its text sits inside the card's edge.
    let frame = Container::new(ui.ctx(), Surface::Toast).frame(ui.ctx(), t.panel, Side::Left).inner_margin(egui::Margin::symmetric(12, 6));
    let inner = (width - frame.total_margin().sum().x).max(0.0);
    let mut card = ui.new_child(UiBuilder::new().max_rect(room).layout(egui::Layout::top_down(egui::Align::Min)));
    let (mut stop_generation, mut stop_import) = (false, false);
    let shown = frame.show(&mut card, |ui| {
        ui.set_width(inner);
        if let Some(p) = &generation {
            let fraction = p.percent.map_or(0.0, |pc| f32::from(pc.min(100)) / 100.0);
            stop_generation = progress_action(ui, "generation", &overlay_text(p), "", fraction, CANCEL).clicked();
        }
        if let Some((file, secs)) = &import {
            let status = format!("{:.0} s", secs.max(0.0));
            stop_import = progress_action(ui, "import", &format!("Importing {file}"), &status, 0.0, CANCEL_IMPORT).clicked();
        }
    });
    if stop_generation {
        state.cancel_generation();
    }
    if stop_import {
        state.cancel_import();
    }
    Some(shown.response.rect)
}
