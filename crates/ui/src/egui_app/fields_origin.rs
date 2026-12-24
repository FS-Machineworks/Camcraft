//! The number that a field showed first. A field shows fewer digits than the
//! document stores (four decimals of an inch), so a number typed back after
//! another edit would store the short text. It gives the stored number of the
//! first look again, to the last bit.
//! Provenance: our own commit policy over egui's documented temp data.

use egui::Ui;

/// What a field showed first and what it wrote last. A stored number that is
/// neither came from elsewhere (undo, an agent, another operation): the first
/// look is then of that one.
#[derive(Clone, Copy, PartialEq)]
struct First {
    stored: f64,
    written: f64,
}

/// Draw the field of `v` with `draw`; `shown` is its text of a stored number.
/// `frame` names what the shown number is measured from: each has a first look
/// of its own.
pub(in crate::egui_app) fn kept<R>(
    ui: &mut Ui,
    v: &mut f64,
    frame: u64,
    shown: impl Fn(f64) -> String,
    draw: impl FnOnce(&mut Ui, &mut f64) -> R,
) -> R {
    let key = ui.next_auto_id().with(("first_number", frame));
    let was = ui.data(|d| d.get_temp::<First>(key));
    let mut first = was.filter(|f| *v == f.stored || *v == f.written).unwrap_or(First { stored: *v, written: *v });
    let before = *v;
    let out = draw(ui, v);
    if *v != before && *v != first.stored && shown(*v) == shown(first.stored) {
        *v = first.stored;
    }
    first.written = *v;
    if was != Some(first) {
        ui.data_mut(|d| d.insert_temp(key, first));
    }
    out
}
