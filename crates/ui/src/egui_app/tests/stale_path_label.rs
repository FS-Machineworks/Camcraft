//! #6441: the viewport's heights key says "Cached path · regenerate" while a
//! shown operation draws a cache that is not current, and the label ends
//! only when a regeneration succeeds.
//! Provenance: our own tests over our own overlay; no vendor material.
//! Gate map: covers ui::egui_app::heights_key, ui::path_overlay.

use super::contour_page::contour;
use super::pane_fold::{H, make_stale};
use super::structural::painted;
use super::*;
use crate::egui_app::heights_key::CACHED_NOTE;

fn shown(h: &H) -> bool {
    painted(h).iter().any(|(t, _)| t == CACHED_NOTE)
}

#[test]
fn a_current_path_has_no_cached_label() {
    let h = contour();
    assert!(!shown(&h), "a current path: no label");
}

#[test]
fn a_stale_path_shows_the_cached_label_and_a_hidden_one_does_not() {
    let mut h = contour();
    make_stale(&mut h);
    assert!(shown(&h), "the stale path is drawn: the key names it");
    h.state_mut().state.hidden_paths.push("Contour1".into());
    h.run_steps(2);
    assert!(!shown(&h), "a hidden path is not drawn: no label");
}

#[test]
fn the_label_ends_after_a_successful_regenerate() {
    let mut h = contour();
    make_stale(&mut h);
    assert!(shown(&h));
    h.state_mut().state.pending.push_back(CommandKind::GenerateOperation("Contour1".into()));
    h.state_mut().state.settle();
    h.run_steps(3);
    assert!(!shown(&h), "regenerated: the path is current, the label is gone");
}

#[test]
fn the_label_stays_after_a_failed_regenerate() {
    let mut h = contour();
    make_stale(&mut h);
    let (tx, rx) = std::sync::mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    h.run_steps(1);
    let err = camcraft_app::commands::CommandError::Machining("the test refuses it".into());
    assert!(tx.send(Err(err)).is_ok());
    h.run_steps(3);
    assert!(shown(&h), "the old path is still drawn: the label stays");
}

#[test]
fn the_label_is_a_state_word_and_the_action_only() {
    assert_eq!(CACHED_NOTE, "Cached path \u{b7} regenerate");
    assert!(!CACHED_NOTE.contains('.'), "no reason sentence on the viewport");
}
