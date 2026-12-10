//! #5962 slice 1: the form seam's rows on SolidCraft's kit row. The kit
//! lays out and paints each row's label, the label's hover text and the
//! row's height (`solidcraft_ui_kit::sized_row`). The seam keeps what its
//! pages rely on: a label column that grows with the pane, a `hint` given
//! after its row, and a row whose controls need more than one line.
//! Provenance: our own adapter over SolidCraft's public kit layout API
//! (MIT OR Apache-2.0 at the pinned rev; decision 655).

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Align, Id, Layout, Rect, Ui};
use solidcraft_ui_kit as kit;

/// The narrowest label column a seam row gives when the pane has room:
/// the kit's widest label column (1.6 x the `form_label_width` token).
pub fn label_floor() -> f32 {
    solidcraft_theme::Tokens::get().form_label_width * 1.6
}

/// The kit's gutter between the label column and the control column of a
/// form with a fixed label column (`space_14`).
pub fn label_gap() -> f32 {
    solidcraft_theme::Tokens::get().space_14
}

/// The label column of a seam row `available` wide: half the row, at
/// least [`label_floor`], and never so wide that a `ctrl_w` control loses
/// its room.
pub fn label_width(available: f32, ctrl_w: f32) -> f32 {
    let room = (available - label_gap() - ctrl_w).max(0.0);
    (available * 0.5).max(label_floor()).min(room)
}

/// What one row remembers from one frame to the next: the help a `hint`
/// gave after it, and the height its controls needed past one line.
#[derive(Clone)]
struct Entry {
    seen: u64,
    hint: Option<(u64, Arc<str>)>,
    tall: f32,
    /// How often the row grew while it stayed on screen: a control that
    /// fills whatever height it gets stops growing after [`MAX_GROWTH`].
    grown: u8,
}

/// The most times one row grows while it stays on screen.
const MAX_GROWTH: u8 = 2;

/// The rows' memory. Only a row with a hint or a tall control has an
/// entry, and an entry no row touched in the last frame goes at the next
/// frame's first look, so the book holds at most the rows on screen.
#[derive(Clone, Default)]
struct Book {
    frame: u64,
    rows: HashMap<Id, Entry>,
}

fn book_id() -> Id {
    Id::unique("camcraft.form.row_book")
}

fn last_row_id() -> Id {
    Id::unique("camcraft.form.last_row")
}

fn with_book<R>(ui: &Ui, f: impl FnOnce(&mut Book, u64) -> R) -> R {
    let frame = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|d| {
        let book = d.get_temp_mut_or_default::<Book>(book_id());
        if book.frame != frame {
            book.rows.retain(|_, e| e.seen.saturating_add(1) >= frame);
            book.frame = frame;
        }
        f(book, frame)
    })
}

/// How many rows the book holds now (the leak pin).
#[cfg(test)]
pub(super) fn book_len(ctx: &egui::Context) -> usize {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Book>(book_id()).rows.len())
}

/// The hints the book holds now (the per-frame pin: a hint that does not
/// change is not copied again).
#[cfg(test)]
pub(super) fn book_hints(ctx: &egui::Context) -> Vec<Arc<str>> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Book>(book_id()).rows.values().filter_map(|e| e.hint.as_ref().map(|h| h.1.clone())).collect())
}

/// One seam row on the kit's row: `label` in a label column `label_w`
/// wide, `tip` (else the help a [`hint_last_row`] gave last frame) as the
/// label's hover text, and `add`'s controls in the control column, right to
/// left as the seam always laid them. Gives `add`'s answer and the control
/// column's rect.
pub(super) fn row<R>(ui: &mut Ui, label: &str, label_w: f32, tip: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> (R, Rect) {
    let key = ui.scope_id().with(("camcraft.form.row", label));
    let (kept, tall, grown) = with_book(ui, |b, frame| match b.rows.get_mut(&key) {
        Some(e) => {
            e.seen = frame;
            let hint = e.hint.as_ref().filter(|h| h.0.saturating_add(1) >= frame).map(|h| h.1.clone());
            (hint, e.tall, e.grown)
        }
        None => (None, 0.0, 0),
    });
    let frame = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|d| d.insert_temp(last_row_id(), (frame, key)));
    let line = kit::row_height();
    let height = line.max(tall);
    let tip = tip.or(kept.as_deref());
    let (out, control, used) = kit::settings_form(ui, label_w, |ui| {
        let draw = |ui: &mut Ui| {
            kit::sized_row(ui, label, height, |ui| {
                let control = ui.max_rect();
                let r = super::row_name::kit_row_controls(ui, |ui| ui.with_layout(Layout::right_to_left(Align::Center), add));
                (r.inner, control, r.response.rect.height())
            })
        };
        match tip {
            Some(t) => kit::with_row_label_tooltip(ui, t, draw),
            None => draw(ui),
        }
    });
    // A control taller than one line (a notes field) gets a row that holds
    // it: the kit row clips its controls to its height, so the height is
    // kept for the next pass and this pass is drawn again. A control that
    // fills the height it gets grows at most MAX_GROWTH times; a row whose
    // controls fit one line again goes back to the kit's height.
    let grow = used > height + 0.5 && grown < MAX_GROWTH;
    let back = tall > 0.0 && used <= line + 0.5;
    if grow || back {
        with_book(ui, |b, frame| {
            let e = b.rows.entry(key).or_insert(Entry { seen: frame, hint: None, tall: 0.0, grown: 0 });
            e.seen = frame;
            if grow {
                e.tall = used;
                e.grown = e.grown.saturating_add(1);
            } else {
                e.tall = 0.0;
                e.grown = 0;
            }
        });
        if grow {
            ui.ctx().request_discard("a seam row's controls need more height");
        }
    }
    (out, control)
}

/// Give `help` to the row drawn last this frame, as its label's hover
/// text from the next frame on. False when no row was drawn yet this frame.
pub(super) fn hint_last_row(ui: &Ui, help: &str) -> bool {
    let frame = ui.ctx().cumulative_frame_nr();
    let last: Option<(u64, Id)> = ui.ctx().data(|d| d.get_temp(last_row_id()));
    let Some((_, key)) = last.filter(|l| l.0 == frame) else {
        return false;
    };
    let fresh = with_book(ui, |b, frame| {
        let e = b.rows.entry(key).or_insert(Entry { seen: frame, hint: None, tall: 0.0, grown: 0 });
        e.seen = frame;
        match &mut e.hint {
            Some((at, text)) if &**text == help => {
                *at = frame;
                false
            }
            _ => {
                e.hint = Some((frame, Arc::from(help)));
                true
            }
        }
    });
    // The label shows a new hint from the next frame on.
    if fresh {
        ui.ctx().request_repaint();
    }
    true
}

#[cfg(test)]
#[path = "kit_row_tests.rs"]
mod tests;
