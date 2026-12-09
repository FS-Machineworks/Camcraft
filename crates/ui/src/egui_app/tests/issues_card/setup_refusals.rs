//! #6185 part 2: the Properties chip, the machine library row and the
//! trunnion and rotary pages say a state as one word; every reason that
//! they lost is a row of the Issues card, and the row cache holds only the
//! rows of the current edit revision.
//! Gate map: covers ui::egui_app::issues_card (setup_refusals, rows) and
//! ui::egui_app::workspace (fold_state).
//! Provenance: our own tests over our own UI; no HSMWorks material.

use super::super::pane_fold::seeded;
use super::*;
use crate::egui_app::workspace::fold_state;
use crate::state::UiTarget;

fn run(state: &mut State, k: CommandKind) {
    state.pending.push_back(k);
    state.drain_actions();
}

fn collect(state: &State) -> Vec<rows::IssueRow> {
    rows::collect(state)
}

/// The Properties chip is the word and has no tooltip text, for a refused
/// and for a stale operation. The word is the band's.
#[test]
fn the_properties_chip_has_the_word_and_no_reason() {
    let mut h = seeded();
    h.state_mut().state.ui_target = UiTarget::Operation("Contour1".into());
    let chip = fold_state::properties_state(&h.state().state).expect("a chip");
    assert!(chip.text.starts_with("Post refused"), "{}", chip.text);
    assert!(chip.detail.is_empty(), "no refusal reason on the chip: {}", chip.detail);
    let row = collect(&h.state().state).into_iter().find(|r| r.cause.contains("the post refuses it")).expect("the card keeps it");
    assert!(row.cause.contains("warnings stop the post"), "{}", row.cause);
    make_stale(&mut h);
    let chip = fold_state::properties_state(&h.state().state).expect("a chip");
    assert_eq!(chip.text, "Stale", "the band's word");
    assert!(chip.detail.is_empty(), "no stale reason on the chip: {}", chip.detail);
    let why = {
        let st = &h.state().state;
        let e = model::find_by_name(&st.world, "Contour1").expect("op");
        camcraft_app::operation::stale_reason(&st.world, &e).unwrap_or_else(|| "its inputs changed".to_owned())
    };
    assert!(collect(&h.state().state).iter().any(|r| r.level == Level::Stale && r.cause.contains(&why)));
}

/// A trunnion mount that the post refuses: the page says "Post refused",
/// the card has the reason, and the cache holds nothing once it is fixed.
#[test]
fn a_refused_trunnion_mount_has_its_reason_in_the_card_only() {
    let mut state = State::new();
    run(&mut state, CommandKind::CreateSetup { name: None, datum_from: None });
    run(&mut state, CommandKind::SetupTrunnion { setup: "Setup1".into(), pivot: Some([310.0, 75.0, -162.5]), datum: None });
    let found: Vec<_> = collect(&state).into_iter().filter(|r| r.cause.contains("trunnion mount")).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].level, Level::Failed);
    assert!(found[0].cause.contains("no machine is mounted"), "{}", found[0].cause);
    assert_eq!(state.checks_cache.setup_refusals.len(), 1);
    for _ in 0..5 {
        let _ = collect(&state);
    }
    assert_eq!(state.checks_cache.setup_refusals.len(), 1, "frames without an edit add nothing");
    run(&mut state, CommandKind::Undo);
    assert!(collect(&state).iter().all(|r| !r.cause.contains("trunnion mount")));
    assert_eq!(state.checks_cache.setup_refusals.len(), 0, "the fixed refusal leaves no row in the cache");
}

/// A stated rotary figure over the machine's own: the page says "Index swing
/// refused", the card has the reason.
#[test]
fn a_refused_rotary_figure_has_its_reason_in_the_card_only() {
    let mut state = State::new();
    run(&mut state, CommandKind::LoadBuiltinMachine("Tormach 770MX + microARC 4".into()));
    run(&mut state, CommandKind::CreateSetup { name: None, datum_from: None });
    run(&mut state, CommandKind::SetupNoseToAxis { setup: "Setup1".into(), value: Some(5000.0) });
    let found: Vec<_> = collect(&state).into_iter().filter(|r| r.cause.contains("index swing")).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].cause.contains("exceeds the machine's own"), "{}", found[0].cause);
    run(&mut state, CommandKind::Undo);
    assert!(collect(&state).iter().all(|r| !r.cause.contains("index swing")));
    assert_eq!(state.checks_cache.setup_refusals.len(), 0);
}

/// Opening another document replaces the cached rows (`doc_version` only grows).
#[test]
fn opening_a_document_clears_the_setup_rows() {
    let mut state = State::new();
    run(&mut state, CommandKind::CreateSetup { name: None, datum_from: None });
    run(&mut state, CommandKind::SetupTrunnion { setup: "Setup1".into(), pivot: Some([1.0, 2.0, 3.0]), datum: None });
    let _ = collect(&state);
    assert_eq!(state.checks_cache.setup_refusals.len(), 1);
    state.world = camcraft_app::world::new_world();
    state.doc_version += 1;
    let _ = collect(&state);
    assert_eq!(state.checks_cache.setup_refusals.len(), 0);
}
