//! Each place of the window that shows a refusal, over each form that the gate and
//! the engine give it: none has the words of the gate or the engine, and a text of a
//! post script keeps its mark.
//! Provenance: our own tests over our own refusal text.

use std::path::PathBuf;

use camcraft_app::post::engine::extension_of;
use camcraft_app::post_refusal_groups::warning_list;
use camcraft_app::posting::Refusal;

use camcraft_app::post::engine::SCRIPT_MESSAGE_PREFIX as MARK;

use super::shop_text;
use crate::egui_app::issues_card::rows;
use crate::egui_app::post_refusal::PostRefusal;
use crate::state::State;

const SAID: &str = "machine LinuxCNC 3-axis does not state its safe Z retract; set the post option Retract to G28, G30 or None";

/// (the raw text, the words that must stay, whether a script wrote a part of it).
fn forms() -> Vec<(String, Vec<&'static str>, bool)> {
    let mark = |s: &str| format!("[script message] {s}");
    let many: Vec<String> = (0..400).map(|i| mark(&format!("Drill{}: rapid move {i} travels through stock", i % 7))).collect();
    let script = "function refuse(why) {\n  throw new Error(why);\n}\nfunction check() {\n  refuse(\"one preset for each file\");\n}\ncheck();\n";
    let stack = extension_of(script).expect_err("the script refuses").shown();
    assert!(stack.contains("script message"), "the engine marks a script's text: {stack}");
    let grouped = warning_list(&many);
    assert!(grouped.contains(" group(s)"), "a long list is in groups: {grouped}");
    let own = "Contour1: the path is stale; Drill1: no path";
    vec![
        (format!("post blocked - {}", warning_list(&[mark(SAID)])), vec![SAID], true),
        (format!("post blocked - Setup2: {}", warning_list(&["Face1: a gouge".into(), mark(SAID)])), vec!["Setup2: Face1: a gouge; [script message] ", SAID], true),
        (format!("post blocked - {}", warning_list(&[mark("a"), mark("b")])), vec!["[script message] a; [script message] b"], true),
        (format!("post blocked - {grouped}"), vec!["Drill1: "], true),
        (format!("post engine: {stack}"), vec!["one preset for each file"], true),
        (format!("post blocked - {own}"), vec![own], false),
        (format!("post blocked - {}", warning_list(&["Face1: a gouge".into(), "Face2: a gouge".into()])), vec!["Face1: a gouge; Face2: a gouge"], false),
        ("Agie Wire EDM post blocked - Punch1: wire slug: the tabs do not hold it".into(), vec!["Punch1: wire slug"], false),
        ("setup 'Setup1' has no machine".into(), vec!["setup 'Setup1' has no machine"], false),
    ]
}

fn clean(place: &str, raw: &str, shown: &str, keep: &[&str], script: bool) {
    assert_eq!(shown.contains(MARK), script, "{place}: whose words are these: {shown}\nraw: {raw}");
    for word in ["post blocked", "warning(s): ", "preview_post", ".cps:", "    at "] {
        assert!(!shown.contains(word), "{place} shows {word:?}: {shown}\nraw: {raw}");
    }
    for k in keep {
        assert!(shown.contains(k), "{place} lost {k:?}: {shown}\nraw: {raw}");
    }
}

#[test]
fn no_place_shows_the_words_of_the_gate_or_the_engine() {
    for (raw, keep, script) in forms() {
        clean("the function", &raw, &shop_text(&raw), &keep, script);
        let mut state = State::new();
        state.post_refusal = Some(PostRefusal::new(&state, PathBuf::from("part.nc"), Refusal::from(raw.clone())));
        let refusal = state.post_refusal.as_ref().expect("kept");
        assert_eq!(refusal.reason, raw, "the raw text is kept");
        clean("Details", &raw, &refusal.shown(), &keep, script);
        let toast = refusal.toast_text(state.doc_version);
        clean("the toast", &raw, &toast, &[], script);
        let row = rows::collect(&state).into_iter().find(|r| r.fix == rows::Fix::ShowRefusal).expect("the Issues row");
        clean("the Issues card", &raw, &row.cause, &keep, script);
        state.post_refusal = None;
        state.warn_post(&raw);
        let rows = rows::collect(&state);
        assert!(!rows.is_empty(), "a post warning is a row");
        let row = rows.iter().find(|r| keep.iter().any(|k| r.cause.contains(k))).expect("the row of the warning");
        clean("the row of a warning", &raw, &row.cause, &keep, script);
        clean("the status line", &raw, &state.status, &[], false);
    }
}

#[test]
fn a_number_in_front_of_other_words_stays() {
    for s in ["Setup2 has 3 warning(s)", "12 warnings", "and 3 more group(s) with 12 warning(s)"] {
        assert_eq!(shop_text(s), s);
    }
}
