//! #7967: a straight plunge into material that the tool cannot make is a
//! finding of `camcraft-sim check` on its NC line, and a property that the
//! T map does not state is not judged.
//! Gate map: camcraft_simview::check::entry, camcraft_sim::verify::nc_plunge.
//! Provenance: our own program, from the probe of issue #7967.

use super::{check, text, tmp, STOCK};

/// The issue's program: a ramp that stops at Z-1, then a plunge to Z-9 on line 9.
const NC: &str = "G21\nG90 G17 G94 G54 G40 G49 G80\nT1 M6\nG43 H1\nS8000 M3\nG0 X-30. Y0. Z10.\nG0 Z1.\n\
G1 X-20. Z-1. F300.\nG1 Z-9. F5000.\nG0 Z10.\nM5\nM30\n";

fn run(name: &str, tools: &str) -> (Option<i32>, String) {
    let nc = tmp(&format!("entry-{name}.nc"), NC);
    let args = [&nc, "--dialect", "fanuc", "--stock", STOCK, "--tools", tools, "--wcs", "G54=0,0,50", "--start", "-30,0,100"];
    let o = check(&args);
    (o.status.code(), text(&o))
}

#[test]
fn check_entry_names_a_plunge_by_a_tool_with_no_centre_edge() {
    let (code, out) = run("nocentre", "T1=10:flute=20:holder=40x50:no-center-cut");
    assert_eq!(code, Some(2), "{out}");
    let want = "FAIL        entry: line 9: T1 plunges straight into material at X-20.000 Y0.000 Z-9.000, and it does not cut at its centre";
    assert!(out.contains(want), "{out}");
}

#[test]
fn check_entry_names_a_plunge_past_the_flute() {
    let (code, out) = run("deep", "T1=10:flute=6:holder=40x50:center-cut");
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("FAIL        entry: line 9: T1 plunges straight into material"), "{out}");
    assert!(out.contains("past its 6.000 mm flute"), "{out}");
}

#[test]
fn check_entry_passes_a_plunge_that_the_tool_can_make() {
    let (_, out) = run("clean", "T1=10:flute=20:holder=40x50:center-cut");
    assert!(out.contains("PASS        entry: each straight plunge into material (1)"), "{out}");
    assert!(!out.contains("FAIL"), "{out}");
}

#[test]
fn check_entry_is_not_judged_where_the_t_map_does_not_state_the_tool() {
    let (code, out) = run("unstated", "T1=10:flute=20:holder=40x50");
    assert_eq!(code, Some(3), "{out}");
    let line = "NOT JUDGED  entry: line 9: T1 plunges straight into material, and the T map does not state";
    assert!(out.contains(&format!("{line} if it cuts at its centre")), "{out}");
    assert!(!out.contains("PASS        entry"), "{out}");
    let (_, out) = run("noflute", "T1=10:center-cut");
    assert!(out.contains(&format!("{line} its flute length")), "{out}");
    // A ball tool cuts at its centre without the word.
    let (_, out) = run("ball", "T1=10:ball:flute=20:holder=40x50");
    assert!(out.contains("PASS        entry"), "{out}");
}

#[test]
fn check_entry_words_that_disagree_are_refused() {
    let (code, out) = run("both", "T1=10:center-cut:no-center-cut");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("T1 states center-cut or no-center-cut two times"), "{out}");
}

fn run_body(name: &str, body: &str, tools: &str) -> (Option<i32>, String) {
    let nc_text = format!(
        "G21\nG90 G17 G94 G54 G40 G49 G80\nT1 M6\nG43 H1\nS8000 M3\nG0 X-30. Y0. Z10.\n{body}G0 Z10.\nM5\nM30\n"
    );
    let nc = tmp(&format!("entry-{name}.nc"), &nc_text);
    let args = [&nc, "--dialect", "fanuc", "--stock", STOCK, "--tools", tools, "--wcs", "G54=0,0,50", "--start", "-30,0,100"];
    let o = check(&args);
    (o.status.code(), text(&o))
}

#[test]
fn check_entry_accumulates_steps_thinner_than_the_stock_cell() {
    use std::fmt::Write;
    let mut body = String::from("G0 X-20. Y0. Z10.\nG0 Z0.\n");
    for k in 1..=90 {
        let _ = writeln!(body, "G1 Z-{:.1} F300.", 0.1 * f64::from(k));
    }
    let (code, out) = run_body("thin-nocentre", &body, "T1=10:flute=20:holder=40x50:no-center-cut");
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("FAIL        entry:"), "{out}");
    assert!(!out.contains("PASS        entry"), "{out}");

    let (code, out) = run_body("thin-deep", &body, "T1=10:flute=6:holder=40x50:center-cut");
    assert_eq!(code, Some(2), "{out}");
    assert!(out.contains("FAIL        entry: line 69:"), "{out}");
    assert!(out.contains("6.100 mm deep, past its 6.000 mm flute"), "{out}");

    let (_, out) = run_body("thin-clean", &body, "T1=10:flute=20:holder=40x50:center-cut");
    assert!(out.contains("PASS        entry: each straight plunge into material (1)"), "{out}");
    assert!(!out.contains("FAIL"), "{out}");
}

#[test]
fn check_entry_does_not_pass_a_plunge_under_the_probe_resolution() {
    let body = "G0 X-20. Y0. Z10.\nG0 Z0.\nG1 Z-0.1 F300.\nG1 X0. F300.\n";
    let (code, out) = run_body("under-res", body, "T1=10:flute=20:holder=40x50:center-cut");
    assert_eq!(code, Some(3), "{out}");
    assert!(out.contains("NOT JUDGED  entry:"), "{out}");
    assert!(out.contains("stock probe resolution"), "{out}");
    assert!(!out.contains("PASS        entry"), "{out}");
}
