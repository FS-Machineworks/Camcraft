//! #5504 (revD slice 10b): the Checks tab of the Issues card. One row for
//! collision, machine travel and fixture, each with a glyph and a word;
//! a check that did not run is never shown as passed.
//! Gate map: covers ui::egui_app::issues_card (checks).
//! Provenance: our own tests over our own UI; no HSMWorks material.

use super::super::pane_fold::{make_stale, seeded};
use super::super::structural::painted;
use super::*;
use crate::egui_app::issues_card::checks::{self, Check, Verdict};

#[test]
fn a_check_that_did_not_run_is_not_shown_as_passed() {
    let mut h = seeded();
    make_stale(&mut h);
    let rows = checks::collect(&h.state().state);
    assert_eq!(rows.iter().map(|r| r.check).collect::<Vec<_>>(), [Check::Collision, Check::Travel, Check::Fixture]);
    // The seed has no machine, and its one operation is stale now: no
    // check judged the program, so none may say passed.
    for r in &rows {
        assert_ne!(r.verdict, Verdict::Passed, "{:?} did not judge everything: {r:?}", r.check);
    }
    let travel = &rows[1];
    assert_eq!(travel.verdict, Verdict::DidNotRun, "{travel:?}");
    assert!(travel.cause.starts_with("No machine"), "{travel:?}");
    open_card(&mut h);
    h.get_by_label("Checks").click();
    h.run_steps(3);
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().filter(|t| t.ends_with("did not run")).count() >= 2, "the words show: {texts:?}");
    assert!(!texts.iter().any(|t| t.ends_with(" passed")), "nothing reads passed: {texts:?}");
}
