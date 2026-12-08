//! #5955: the notices over the view on SolidCraft's kit. A running import
//! shows the kit's progress row with a Cancel that drops the import and
//! changes nothing in the document; a failed import is a row in the Issues
//! card and the kit's notice with the details and OK; the status message is
//! a kit toast that goes after a few seconds, while a refusal on it stays
//! until it is closed or replaced. The import's result comes through a
//! channel the test holds, so no frame races a real importer.
//!
//! Gate map: covers ui::egui_app::view_notices, ui::egui_app::import_failure, ui::state.
//! Provenance: our own tests over our own UI; no HSMWorks material.

use std::sync::mpsc;

use camcraft_app::commands::CommandError;

use super::super::view_notices::{CANCEL_IMPORT, STATUS_SECONDS};
use super::structural::painted;
use super::*;
use egui_kittest::kittest::NodeT;

fn import_row(h: &Harness<'static, ShellUi>) -> Option<String> {
    painted(h).into_iter().map(|(t, _)| t).find(|t| t.starts_with("Importing "))
}

fn shows(h: &Harness<'static, ShellUi>, text: &str) -> bool {
    painted(h).iter().any(|(t, _)| t == text)
}

#[test]
fn a_running_import_shows_its_progress_row_and_cancel_changes_nothing() {
    let mut h = shell_harness();
    h.run();
    assert!(import_row(&h).is_none(), "no progress row at rest");
    let before = (h.state().state.history.done_len(), h.state().state.doc_version);
    let (tx, rx) = mpsc::channel();
    h.state_mut().state.import_with_for_test(std::path::PathBuf::from("bracket.step"), rx);
    h.run_steps(2);
    let row = import_row(&h).expect("the progress row shows while the import runs");
    assert_eq!(row, "Importing bracket.step");
    let ([x0, y0], [x1, y1]) = h.state().state.viewport_rect;
    let at = h.get_by_label(CANCEL_IMPORT).rect().center();
    assert!(at.x >= x0 && at.x <= x1 && at.y >= y0 && at.y <= y1, "it lies over the view: {at:?}");
    h.get_by_label(CANCEL_IMPORT).click();
    h.run_steps(2);
    assert!(import_row(&h).is_none(), "Cancel ends the row");
    assert!(!h.state().state.import_in_progress(), "nothing imports after Cancel");
    let status = h.state().state.status.clone();
    assert_eq!(status, "import of bracket.step cancelled - the document is unchanged");
    // A worker that still finishes lands nothing: nobody listens.
    assert!(tx.send(Err(CommandError::Needs("late".into()))).is_err(), "the cancelled import's result is dropped");
    h.run_steps(2);
    assert_eq!((h.state().state.history.done_len(), h.state().state.doc_version), before, "the document is unchanged");
    assert!(h.state().state.import_failure.is_none(), "a cancel is no failure");
}

#[test]
fn a_failed_import_lands_in_the_issues_card_and_its_notice() {
    let mut h = shell_harness();
    h.run();
    let before = h.state().state.history.done_len();
    let (tx, rx) = mpsc::channel();
    h.state_mut().state.import_with_for_test(std::path::PathBuf::from("bracket.step"), rx);
    h.run_steps(2);
    assert!(tx.send(Err(CommandError::Needs("the file has no solid".into()))).is_ok());
    h.run_steps(3);
    let failure = h.state().state.import_failure.clone().expect("the failure is kept");
    assert_eq!((failure.file.as_str(), failure.reason.as_str()), ("bracket.step", "the file has no solid"));
    let rows = crate::egui_app::issues_card::rows::collect(&h.state().state);
    assert!(
        rows.iter().any(|r| r.cause == "Import of bracket.step failed: the file has no solid. The document is unchanged."),
        "the failure is a row of the Issues card: {rows:?}"
    );
    assert!(h.query_by_label("bracket.step could not be imported. The document is unchanged.").is_some(), "the kit notice names the file");
    assert!(h.query_by_label("the file has no solid").is_some(), "and the reason");
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert!(h.query_by_label("the file has no solid").is_none(), "OK closes the notice");
    assert!(h.state().state.import_failure.is_some(), "the row stays");
    assert_eq!(h.state().state.history.done_len(), before, "a failed import writes no history");
    assert!(import_row(&h).is_none(), "the progress row has gone");
}

#[test]
fn an_ordinary_status_toast_goes_and_a_refusal_stays_until_closed() {
    let mut h = shell_harness();
    h.run();
    h.state_mut().state.status = "saved part.camproj".to_owned();
    h.run_steps(2);
    assert!(shows(&h, "saved part.camproj"), "the status shows as a toast");
    // The harness clock steps a quarter second a frame.
    let past = (STATUS_SECONDS * 4.0) as usize + 8;
    h.run_steps(past);
    assert!(!shows(&h, "saved part.camproj"), "an ordinary status goes by itself");
    h.state_mut().state.status = "import refused: the file has no solid".to_owned();
    h.run_steps(past);
    assert!(shows(&h, "import refused: the file has no solid"), "a refusal never times out");
    // Its close (level with its words, at its right) ends it.
    let at = painted(&h).into_iter().find(|(t, _)| t == "import refused: the file has no solid").map(|(_, p)| p).expect("painted");
    let close = h
        .query_all_by_role(egui::accesskit::Role::Button)
        .filter(|n| n.rect().center().x > at.x + 40.0 && (n.rect().center().y - at.y).abs() < 16.0)
        .min_by(|a, b| (a.rect().center().y - at.y).abs().total_cmp(&(b.rect().center().y - at.y).abs()))
        .expect("the toast's close");
    close.click();
    h.run_steps(2);
    assert!(!shows(&h, "import refused: the file has no solid"), "its close ends it");
    assert_eq!(h.state().state.status, "import refused: the file has no solid", "the status itself is not changed");
}

#[test]
fn a_long_status_is_cut_in_its_toast_and_whole_for_accesskit() {
    let mut h = shell_harness();
    h.run();
    let long = format!("saved {}", "x".repeat(400));
    h.state_mut().state.status = long.clone();
    h.run_steps(2);
    let shown = painted(&h).into_iter().map(|(t, _)| t).find(|t| t.starts_with("saved xxx")).expect("the toast paints the status");
    assert!(shown.ends_with('\u{2026}') && shown.chars().count() < long.chars().count(), "a long status is cut: {}", shown.len());
    assert!(
        h.query_all_by_label_contains("saved xxx").any(|n| n.accesskit_node().value().is_some_and(|v| v == long)),
        "its whole text is in the AccessKit tree"
    );
}
