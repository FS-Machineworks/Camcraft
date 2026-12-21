//! #7967: a straight plunge into standing stock that the tool cannot make is
//! a finding on its NC line: a tool that is not centre-cutting, or a plunge
//! deeper than the flute.
//! Gate map: camcraft_app::nc_sim::entry, camcraft_sim::verify::nc_plunge.
//! Provenance: our own programs, from the probe of issue #7967.

use super::*;

/// The 3 lines before each body.
const HEAD: &str = "G21 G17 G90 G94 G54\nT1 M6\nS8000 M3\n";

/// Run `body` with no target model and T1 as `change` makes it.
fn report(body: &str, change: impl Fn(&mut camcraft_app::tools::Tool)) -> camcraft_app::nc_sim::NcSimReport {
    let mut t = tool(TOOL);
    change(&mut t);
    let opts = NcSimOptions {
        target: Some(Vec::new()),
        tool_map: vec![(1, "LIB-4".into())],
        library: vec![LibraryTool::bare("LIB-4", t)],
        ..Default::default()
    };
    run(&world(), &format!("{HEAD}{body}G0 Z25\nM30"), &opts).expect("simulates")
}

fn findings(body: &str, center_cutting: bool) -> Vec<(usize, NcFindingKind, String)> {
    let r = report(body, |t| t.center_cutting = center_cutting);
    assert_eq!(r.is_clean(), r.findings.is_empty(), "{:?}", r.findings);
    r.findings.into_iter().map(|f| (f.line, f.kind, f.message)).collect()
}

#[test]
fn nc_plunge_after_a_ramp_that_stops_is_found_on_its_line() {
    let f = findings("G0 X-10 Y0 Z21\nG1 X0 Z19 F300\nG1 Z2 F5000\n", true);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].0, f[0].1), (6, NcFindingKind::Plunge), "{f:?}");
    assert!(f[0].2.contains("17.000 mm into standing stock") && f[0].2.contains("flute length"), "{f:?}");
}

#[test]
fn nc_plunge_deeper_than_the_flute_is_found_on_its_line() {
    let f = findings("G0 X0 Y0 Z25\nG1 Z0.5 F8000\n", true);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].0, f[0].1), (5, NcFindingKind::Plunge), "{f:?}");
    assert!(f[0].2.contains("19.500 mm into standing stock"), "{f:?}");
}

#[test]
fn nc_plunge_by_a_tool_that_is_not_centre_cutting_is_found_on_its_line() {
    let body = "G0 X0 Y0 Z25\nG1 Z17 F300\n";
    let f = findings(body, false);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].0, f[0].1), (5, NcFindingKind::Plunge), "{f:?}");
    assert!(f[0].2.contains("not centre-cutting"), "{f:?}");
    assert!(findings(body, true).is_empty(), "a centre-cutting tool inside its flute is clean");
}

#[test]
fn nc_plunge_of_the_issue_table_has_both_faults_for_a_tool_that_is_not_centre_cutting() {
    let f = findings("G0 X0 Y0 Z25\nG1 Z0.5 F8000\n", false);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f.iter().all(|(line, kind, _)| (*line, *kind) == (5, NcFindingKind::Plunge)), "{f:?}");
}

#[test]
fn nc_helix_entry_of_a_tool_that_is_not_centre_cutting_is_clean() {
    let turn = "I-1.5 J0 F300\n";
    let f = findings(&format!("G0 X1.5 Y0 Z20.5\nG3 X1.5 Y0 Z19 {turn}G3 X1.5 Y0 Z18 {turn}G3 X1.5 Y0 {turn}"), false);
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn nc_plunge_depth_that_is_not_judged_is_said() {
    let body = "G0 X0 Y0 Z26\n";
    let says = |r: &camcraft_app::nc_sim::NcSimReport| r.notes.iter().any(|n| n.starts_with("T1 'LIB-4'") && n.contains("plunge depth is not judged"));
    assert!(says(&report(body, |t| t.kind = camcraft_app::tools::ToolKind::Bore)));
    assert!(!says(&report(body, |_| ())));
}
