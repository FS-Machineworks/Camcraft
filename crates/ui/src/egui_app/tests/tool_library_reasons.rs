//! #6300 (UI audit #6292, group C): the tool library window shows a state
//! word where a page printed a reason; every reason is a row of the Issues
//! card, and the window's posted reasons stay bounded and go with it.
//! Gate map: covers ui::egui_app::tool_library_dialog (frame, assembly_group)
//! and ui::egui_app::issues_card (tool_library_reasons).
//! Provenance: our own structural tests over the AccessKit tree; no HSMWorks
//! material involved.

use super::super::tool_library_editor::{H, click_window_button, draft, tool};
use super::{apply_holder, holder, pick, shows, window};
use crate::egui_app::issues_card::rows::{Level, collect};
use crate::egui_app::issues_card::tool_library_reasons::{REFUSED, WARNING};

const TOOL: &str = "EM-0600-4FL";

/// Some row of the Issues card says `text` (the whole document's rows).
pub(in crate::egui_app::tests) fn row_has(h: &H, text: &str) -> bool {
    collect(&h.state().state).iter().any(|r| r.cause.contains(text))
}

fn reasons(h: &H) -> usize {
    h.state().state.tool_library.as_ref().map_or(0, |v| v.reasons.len())
}

#[test]
fn a_refused_command_shows_one_word_and_its_reason_is_an_issues_row() {
    let mut h = window();
    pick(&mut h, "BT30 Weldon 12 mm");
    apply_holder(&mut h);
    let err = h.state().state.error_for(crate::state::ErrorScope::Tool).unwrap_or_default().to_owned();
    assert!(err.contains("holder not set"), "{err}");
    assert!(shows(&h, REFUSED), "the window says only that it was refused");
    assert!(!shows(&h, &err));
    let hit = collect(&h.state().state).into_iter().find(|r| r.cause.contains(&err)).expect("the reason is an Issues row");
    assert_eq!(hit.level, Level::Failed);
    assert!(hit.cause.starts_with("Tool library: "), "{}", hit.cause);
}

#[test]
fn the_warnings_of_the_assembly_group_are_one_word_and_issues_rows() {
    let mut h = window();
    pick(&mut h, "ER20 chuck");
    apply_holder(&mut h);
    let shank = tool(&h, TOOL).shank_len;
    draft(&mut h).shank_len = shank + 10.0;
    click_window_button(&mut h, "Apply");
    h.run_steps(2);
    assert!(holder(&mut h).reseeded);
    assert!(shows(&h, WARNING), "one warning word");
    assert!(!shows(&h, "The tool length changed"));
    let hit = collect(&h.state().state).into_iter().find(|r| r.cause.contains("The tool length changed")).expect("an Issues row");
    assert_eq!(hit.level, Level::Review, "a warning is a review row, not a failure");
}

#[test]
fn the_posted_reasons_are_replaced_each_frame_and_go_with_the_window() {
    let mut h = window();
    pick(&mut h, "BT30 Weldon 12 mm");
    h.run_steps(3);
    let n = reasons(&h);
    assert!(n > 0, "a refused shank posts a reason");
    h.run_steps(20);
    assert_eq!(reasons(&h), n, "still frames do not add reasons");
    h.state_mut().state.close_tool_library();
    h.run_steps(2);
    assert_eq!(reasons(&h), 0, "a closed window holds none");
    assert!(!row_has(&h, "does not fit"), "and the Issues card shows none of its rows");
}
