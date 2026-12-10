//! #5962 slice 2: the seam's fields fill the control column of a kit row,
//! as the kit's own fields fill theirs. The row lays its controls left to
//! right, in the order the page draws them (the kit's order, and the Tab
//! order). The other controls of a row (a check box, a dropdown, a button)
//! keep their own width; the fields share what is left. That rest is known
//! only after the row drew, so a row that mixes fields with other controls
//! keeps the width of the others for the next frame.
//! Provenance: our own adapter over egui's documented layout API and the
//! kit's row (MIT OR Apache-2.0 at the pinned rev; decision 655).

use std::collections::HashMap;

use egui::{Align, Id, InnerResponse, Layout, Ui};

/// The narrowest a field gets in a row that has many controls.
pub const FIELD_MIN_W: f32 = 40.0;

/// What a row that mixes fields with other controls measured in its last
/// frame: the width of everything but the fields, and how many fields.
#[derive(Clone, Copy)]
struct Measure {
    seen: u64,
    others: f32,
    fields: u32,
}

/// The rows' measures. Only a row with a field and another control has
/// one, and a measure no row touched in the last frame goes at the next
/// frame's first look (the first kit row drawn), so the book holds at most
/// the mixed rows of one frame.
#[derive(Clone, Default)]
struct Book {
    frame: u64,
    rows: HashMap<Id, Measure>,
}

/// The row whose controls draw now: each field's share of the column, and
/// what the fields took so far.
#[derive(Clone, Copy)]
struct Open {
    share: f32,
    fields: u32,
    taken: f32,
}

fn book_id() -> Id {
    Id::unique("camcraft.form.fill_book")
}

fn open_id() -> Id {
    Id::unique("camcraft.form.fill_open")
}

fn with_book<R>(ui: &Ui, f: impl FnOnce(&mut Book, u64) -> R) -> R {
    let frame = ui.ctx().cumulative_frame_nr();
    ui.ctx().data_mut(|d| {
        let book = d.get_temp_mut_or_default::<Book>(book_id());
        if book.frame != frame {
            book.rows.retain(|_, m| m.seen.saturating_add(1) >= frame);
            book.frame = frame;
        }
        f(book, frame)
    })
}

fn set_open(ui: &Ui, open: Option<Open>) {
    ui.ctx().data_mut(|d| d.insert_temp(open_id(), open));
}

fn open(ui: &Ui) -> Option<Open> {
    ui.ctx().data(|d| d.get_temp::<Option<Open>>(open_id())).flatten()
}

/// Draw `add` as the controls of the kit row `key`, left to right in the
/// control column, with each seam field at its share of the column.
pub(super) fn controls<R>(ui: &mut Ui, key: Id, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let column = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let last = with_book(ui, |b, _| b.rows.get(&key).copied());
    let share = match last {
        Some(m) if m.fields > 0 => ((column - m.others - gap * m.fields.saturating_sub(1) as f32) / m.fields as f32).max(FIELD_MIN_W),
        _ => column,
    };
    let outer = open(ui);
    set_open(ui, Some(Open { share, fields: 0, taken: 0.0 }));
    let r = ui.with_layout(Layout::left_to_right(Align::Center), add);
    let done = open(ui);
    set_open(ui, outer);
    let Some(done) = done.filter(|d| d.fields > 0) else {
        return r;
    };
    // The width of the row's other controls and of the gaps between them.
    let others = r.response.rect.width() - done.taken - gap * done.fields.saturating_sub(1) as f32;
    if others > 0.5 {
        let changed = with_book(ui, |b, frame| {
            let m = b.rows.entry(key).or_insert(Measure { seen: frame, others: 0.0, fields: 0 });
            let changed = m.fields != done.fields || (m.others - others).abs() > 0.5;
            *m = Measure { seen: frame, others, fields: done.fields };
            changed
        });
        // Only a row whose controls ran past the column draws again at
        // once; a row that fitted takes the new measure on its next frame.
        if changed && r.response.rect.width() > column + 0.5 {
            ui.ctx().request_repaint();
        }
    }
    r
}

/// The width of a seam field drawn now: its share of the control column
/// in a kit row (never more than the room left), else `fallback`.
pub fn field_width(ui: &Ui, fallback: f32) -> f32 {
    let Some(mut o) = open(ui) else {
        return fallback;
    };
    let w = o.share.min(ui.available_width()).max(FIELD_MIN_W);
    o.fields = o.fields.saturating_add(1);
    o.taken += w;
    set_open(ui, Some(o));
    w
}

/// How many rows the book holds now (the leak pin).
#[cfg(test)]
pub(super) fn book_len(ctx: &egui::Context) -> usize {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Book>(book_id()).rows.len())
}

#[cfg(test)]
#[path = "kit_fill_tests.rs"]
mod tests;
