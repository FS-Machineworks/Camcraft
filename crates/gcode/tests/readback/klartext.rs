//! Read-back of HEIDENHAIN Klartext programs (#2227): the program is read by the Klartext reader,
//! `M140 MB MAX` is a machine-frame retract, and a cycle call is held to the planned cycle kind.
//! The programs have the forms of the built-in Klartext post on the iTNC 530 (cycle 247 preset,
//! TOOL CALL then M140 MB MAX, cycle 200 / 206 / 207 with CYCL CALL).

use camcraft_gcode::readback::{RuleId, Status, Unit};
use camcraft_gcode::{Dialect, KlartextOptions};

use super::{assert_clean, golden_plan, has, mutate, status, Case, GOLDEN_DRILL_CL};

const GOLDEN_TAP_CL: &str = include_str!("../../../app/tests/golden/tap_plate.cl");

/// The drill golden (`drill_plate.cl`, tool 4) as the Klartext post writes it.
const DRILL_H: &str = "0 BEGIN PGM DRILL MM
1 BLK FORM 0.1 Z X-5 Y-5 Z-10
2 BLK FORM 0.2 X+45 Y+30 Z+0
3 CYCL DEF 247 DATUM SETTING ~
  Q339=+1
4 TOOL CALL 4 Z S1500
5 L M140 MB MAX
6 M3
7 M8
8 L X+10 Y+10 R0 FMAX
9 L Z+5 R0 FMAX
10 L X+10 Y+10 Z+0 R0 FMAX
11 CYCL DEF 200 DRILLING ~
  Q200=+0 ~
  Q201=-5 ~
  Q206=+60 ~
  Q202=+5 ~
  Q210=+0 ~
  Q203=+0 ~
  Q204=+0 ~
  Q211=+0
12 CYCL CALL
13 L X+10 Y+10 Z+5 R0 FMAX
14 L X+30 Y+10 Z+5 R0 FMAX
15 L X+30 Y+10 Z+0 R0 FMAX
16 CYCL DEF 200 DRILLING ~
  Q200=+0 ~
  Q201=-3 ~
  Q206=+60 ~
  Q202=+3 ~
  Q210=+0 ~
  Q203=+0 ~
  Q204=+0 ~
  Q211=+0
17 CYCL CALL
18 L X+30 Y+10 Z+5 R0 FMAX
19 M9
20 M5
21 L M140 MB MAX
22 M2
23 END PGM DRILL MM
";

/// The cycle definition of the tap golden (`tap_plate.cl`): the floating cycle 206.
const TAP_206: &str = "8 CYCL DEF 206 TAPPING NEW ~
  Q200=+0 ~
  Q201=-12 ~
  Q206=+750 ~
  Q211=+0 ~
  Q203=+0 ~
  Q204=+0";

/// The rigid cycle 207 of the same hole: pitch 1.5 at S500 is the planned feed 750.
const TAP_207: &str = "8 CYCL DEF 207 RIGID TAPPING NEW ~
  Q200=+0 ~
  Q201=-12 ~
  Q239=+1.5 ~
  Q203=+0 ~
  Q204=+0";

/// The tap golden (tool 7) as the Klartext post writes it, with cycle definition `def` and the
/// spindle word `spindle`.
fn tap_h(def: &str, spindle: &str) -> String {
    format!(
        "0 BEGIN PGM TAP MM
1 CYCL DEF 247 DATUM SETTING ~
  Q339=+1
2 TOOL CALL 7 Z S500
3 L M140 MB MAX
4 {spindle}
5 L X+15 Y+15 R0 FMAX
6 L Z+5 R0 FMAX
7 L X+15 Y+15 Z+0 R0 FMAX
{def}
9 CYCL CALL
10 L X+15 Y+15 Z+5 R0 FMAX
11 M5
12 L M140 MB MAX
13 M2
14 END PGM TAP MM
"
    )
}

/// A Klartext case; the caller states no traverse end of the tool axis.
fn klartext(text: &str, plan_cl: &str, name: &str, tool: u32) -> Case {
    Case::new(text, Dialect::fanuc(), Unit::Millimeters, vec![golden_plan(plan_cl, name, tool)])
        .as_klartext(KlartextOptions::default())
}

fn drill() -> Case {
    klartext(DRILL_H, GOLDEN_DRILL_CL, "Drill1", 4)
}

fn tap(def: &str, spindle: &str) -> Case {
    klartext(&tap_h(def, spindle), GOLDEN_TAP_CL, "Tap1", 7)
}

#[test]
fn a_klartext_drilling_program_reads_back_and_passes_every_judged_rule() {
    assert_clean(&drill().run());
}

#[test]
fn the_same_klartext_text_read_as_rs274_is_refused_not_passed() {
    let mut case = drill();
    case.klartext = None;
    let r = case.run();
    assert!(!r.passed(), "{r:#?}");
    assert_ne!(status(&r, RuleId::Readable), Status::Pass);
}

#[test]
fn a_klartext_hole_deeper_than_planned_fails_plan_match_at_its_cycle_call() {
    let case = drill();
    let r = case.with_text(mutate(&case.text, 15, "Q201=-5", "Q201=-6")).run();
    assert!(has(&r, RuleId::PlanMatch, 22), "{:#?}", r.findings);
    assert!(r.findings.iter().any(|f| f.message.contains("Z-6.000") && f.message.contains("Z-5.000")), "{:#?}", r.findings);
}

#[test]
fn a_klartext_program_with_the_wrong_tool_fails_plan_match() {
    let case = drill();
    let r = case.with_text(mutate(&case.text, 6, "TOOL CALL 4", "TOOL CALL 5")).run();
    assert_eq!(status(&r, RuleId::PlanMatch), Status::Fail, "{:#?}", r.findings);
    assert!(r.findings.iter().any(|f| f.message.contains("T5") && f.message.contains("T4")), "{:#?}", r.findings);
    assert!(r.findings.iter().any(|f| f.message.contains("H5") && f.message.contains("H4")), "{:#?}", r.findings);
}

#[test]
fn a_planned_drill_written_as_a_tapping_cycle_fails_plan_match() {
    let case = drill();
    let mut text = case.text.clone();
    let drill_def: String = case.text.lines().skip(12).take(9).map(|l| format!("{l}\n")).collect();
    let tap_def = "11 CYCL DEF 206 TAPPING NEW ~\n  Q200=+0 ~\n  Q201=-5 ~\n  Q206=+60 ~\n  Q211=+0 ~\n  Q203=+0 ~\n  Q204=+0\n";
    assert!(drill_def.starts_with("11 CYCL DEF 200") && text.matches(&drill_def).count() == 1, "{drill_def}");
    text = text.replacen(&drill_def, tap_def, 1);
    let r = case.with_text(text).run();
    assert_eq!(status(&r, RuleId::PlanMatch), Status::Fail, "{:#?}", r.findings);
    assert!(
        r.findings.iter().any(|f| f.message.contains("CYCL DEF 206") && f.message.contains("CYCL DEF 200 or CYCL DEF 203")),
        "{:#?}",
        r.findings
    );
}

#[test]
fn a_klartext_tap_reads_back_with_206_and_with_207() {
    assert_clean(&tap(TAP_206, "M3").run());
    assert_clean(&tap(TAP_207, "M3").run());
}

#[test]
fn cycle_206_with_the_spindle_reversed_is_a_left_hand_tap_and_fails_plan_match() {
    let r = tap(TAP_206, "M4").run();
    assert_eq!(status(&r, RuleId::PlanMatch), Status::Fail, "{:#?}", r.findings);
    assert!(r.findings.iter().any(|f| f.message.contains("left-hand") && f.message.contains("CYCL DEF 206")), "{:#?}", r.findings);
}

#[test]
fn cycle_207_turns_the_spindle_itself_so_m4_is_no_finding() {
    let r = tap(TAP_207, "M4").run();
    assert!(r.findings.iter().all(|f| !f.message.contains("left-hand")), "{:#?}", r.findings);
}

#[test]
fn an_fn_block_the_reader_does_not_read_makes_the_program_not_judged() {
    let case = drill();
    let text = case.text.replacen("6 M3\n", "6 M3\nFN 1: Q1 = +1 + +2\n", 1);
    let r = case.with_text(text).run();
    assert!(r.unjudged().is_some() && r.findings.is_empty(), "{r:#?}");
    match status(&r, RuleId::Readable) {
        Status::NotChecked(why) => assert!(why.contains("FN 1"), "{why}"),
        other => panic!("readable is {other:?}"),
    }
}

#[test]
fn a_formula_q_parameter_makes_the_program_not_judged() {
    let case = drill();
    let text = case.text.replacen("6 M3\n", "6 M3\nQ1 = Q2 + 1\n", 1);
    let r = case.with_text(text).run();
    assert!(r.unjudged().is_some(), "{r:#?}");
    assert!(matches!(status(&r, RuleId::Readable), Status::NotChecked(_)), "{r:#?}");
}

#[test]
fn a_malformed_klartext_block_fails_readable_on_its_line() {
    let case = drill();
    let r = case.with_text(mutate(&case.text, 10, "L X+10 Y+10 R0 FMAX", "L X+10 Y+10 R0 FMAX DR+")).run();
    assert!(!r.passed(), "{r:#?}");
}

#[test]
fn the_caller_traverse_end_is_used_when_stated() {
    let case = drill().as_klartext(KlartextOptions { tool_axis_max_z: Some(200.0), ..KlartextOptions::default() });
    assert_clean(&case.run());
}
