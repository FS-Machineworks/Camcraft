//! #6443: a find-a-field request. The command search names a field of the
//! open operation by its row label; the property page focuses that row's
//! control when it draws the row, without changing a value. The request is
//! one slot of egui temp data (no list, nothing that grows) and goes stale
//! after a few frames, so a closed or other page never takes it later.
//! Provenance: our own design over egui's temp data; no vendor material.

use egui::{Context, Id};

/// Frames a request stays valid: the search closes and the page draws in
/// the next frames.
const FRESH_FRAMES: u64 = 3;

fn key() -> Id {
    Id::unique("camcraft.field_find")
}

/// Ask the property page to focus the row labelled `label`.
pub fn request(ctx: &Context, label: &'static str) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(key(), (label, frame)));
}

/// Whether a fresh request names `label`; a matching request is used up.
/// A stale request is dropped.
pub fn take(ctx: &Context, label: &str) -> bool {
    let now = ctx.cumulative_frame_nr();
    let slot: Option<(&'static str, u64)> = ctx.data(|d| d.get_temp(key()));
    match slot {
        Some((l, f)) if now.saturating_sub(f) <= FRESH_FRAMES => {
            let hit = l == label;
            if hit {
                ctx.data_mut(|d| d.remove::<(&'static str, u64)>(key()));
            }
            hit
        }
        Some(_) => {
            ctx.data_mut(|d| d.remove::<(&'static str, u64)>(key()));
            false
        }
        None => false,
    }
}

/// The number of open requests (0 or 1); for the leak pin.
#[cfg(test)]
pub fn open_requests(ctx: &Context) -> usize {
    usize::from(ctx.data(|d| d.get_temp::<(&'static str, u64)>(key())).is_some())
}
