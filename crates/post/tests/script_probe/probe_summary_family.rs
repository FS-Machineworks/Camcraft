//! #7135 acceptance: the four Fanuc-family posts (fanuc, haas,
//! doosan-dnm, mazak) keep each measure-only probe result and end the
//! program with the #7108 summary - one comment line per result, in the
//! #7108 line format, before the end word `M30`:
//! - a program of three measure-only operations (four results) posts to
//!   its golden, with the kept values `#500..#507` and one summary line
//!   per result, each naming its variables (`MEAS #<m> DEV #<m+1>`) and
//!   `PASS` (the end word is reached only when no `#3000` alarm ended
//!   the program);
//! - run in the macro-B controller model (`macro_b`), with the
//!   measure-only stops (`#3006` / `M00`) removed as an operator resuming
//!   them: in tolerance the program ends at `M30` with every result kept
//!   and every deviation near zero; an out-of-tolerance part alarms
//!   (`#3000=1`, Mazak `#3000=21`) naming the axis, with the results
//!   before it kept and the results after it not;
//! - the summary ends with the statement that no results are written to a
//!   file: this family has no documented external-output word form
//!   (#7135, the record in `fanuc.cps`).
//!
//! #8272 (the rework of this PR): the two safety pins of the family -
//! an operation name cannot break out of a summary comment (all four
//! posts), and haas refuses by name a kept pair that lands on its own
//! result or trip variables.
//!
//! Provenance: our own fixtures (`recorded/inputs/probe_t99_*`), the
//! #7108 reference tests (`probe_g10_l20/summary.rs`) and the macro-B
//! controller model; the line format from the LinuxCNC G-code reference
//! via #7108.
//!
//! Gate map (M4.4): covers assets/posts/fanuc.cps, assets/posts/haas.cps,
//! assets/posts/doosan-dnm.cps, assets/posts/mazak.cps.

use crate::macro_b::{self, Stop};
use crate::recorded;

use camcraft_post::post::engine;
use serde_json::{json, Value};

const FANUC: &str = include_str!("../../../../assets/posts/fanuc.cps");
const HAAS: &str = include_str!("../../../../assets/posts/haas.cps");
const DOOSAN: &str = include_str!("../../../../assets/posts/doosan-dnm.cps");
const MAZAK: &str = include_str!("../../../../assets/posts/mazak.cps");

/// The stylus ball radius the macro-B model carries (as
/// `probe_g10_l20`): the tip is the ball centre less this in Z.
const BALL_R: f64 = 2.0;

/// Three measure-only operations, four results: a face (Z), a bore (X and
/// Y centre) and the face again. The bore's shape also holds the face at
/// Z20 at (10, 5). As in `probe_g10_l20/summary.rs`.
fn three_probes() -> String {
    let body = |file: &str, name: &str| -> String {
        recorded::input(file)
            .lines()
            .skip(1)
            .map(|l| if l.starts_with("PARAM OperationName ") { format!("PARAM OperationName {name}") } else { l.to_owned() })
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "; HSMW-CNC v1\n{}\n{}\n{}\n",
        body("probe_t99_face_none.cnc", "Top face"),
        body("probe_t99_bore_none.cnc", "Bore #1"),
        body("probe_t99_face_none.cnc", "Top face again")
    )
}

fn post(cps: &str) -> String {
    let out = engine::run_with(cps, &Value::Null, &three_probes(), &Value::Null).expect("post");
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    out.program
}

/// Reads the golden `crates/post/tests/golden/probe_summary/<name>.nc`, or
/// writes it with WRITE_GOLDEN set. As in `probe_g10_l20/summary.rs`.
fn golden(name: &str, text: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/probe_summary").join(format!("{name}.nc"));
    if std::env::var_os("WRITE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("create the golden dir");
        std::fs::write(&path, text).expect("write the golden");
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read golden {}: {e}; create it with WRITE_GOLDEN=1", path.display()));
    assert_eq!(want.replace("\r\n", "\n"), text, "golden {} is stale; regenerate with WRITE_GOLDEN=1", path.display());
}

/// The four posts, by name.
fn family() -> [(&'static str, &'static str); 4] {
    [("fanuc", FANUC), ("haas", HAAS), ("doosan", DOOSAN), ("mazak", MAZAK)]
}

#[test]
fn the_family_programs_post_to_their_goldens() {
    for (name, cps) in family() {
        golden(name, &post(cps));
    }
}

/// The summary: the #7108 title and one line per result, in the #7108
/// shape, the kept assignments `#500..#507`, and the no-file statement -
/// all before the end word.
#[test]
fn the_summary_names_every_result_before_the_end_word() {
    for (name, cps) in family() {
        let prog = post(cps);
        let lines: Vec<&str> = prog.lines().collect();
        let title = lines
            .iter()
            .position(|l| *l == "(SUMMARY OF 4 PROBE RESULTS - MM)")
            .unwrap_or_else(|| panic!("{name}: no summary title:\n{prog}"));
        let want = [("Top face", "Z"), ("Bore 1", "X"), ("Bore 1", "Y"), ("Top face again", "Z")];
        for (r, (op, axis)) in want.iter().enumerate() {
            let m = 500 + 2 * r;
            let line = lines[title + 1 + r];
            // Mazak writes every comment in upper case (#4531: its ISO tape
            // code table has upper case letters only), so the operation name
            // is compared case-blind.
            assert!(
                line.to_uppercase().starts_with(&format!("(R{} {} {} NOM ", r + 1, op.to_uppercase(), axis)),
                "{name}: {line:?}"
            );
            assert!(line.contains(&format!(" MEAS #{m} DEV #{} ", m + 1)), "{name}: {line:?}");
            assert!(line.ends_with(" TOL 0.5 PASS)"), "{name}: {line:?}");
            // The kept pair is written before the summary names it.
            assert!(lines[..title].iter().any(|l| l.starts_with(&format!("#{m}="))), "{name}: #{m} is not kept");
            assert!(lines[..title].iter().any(|l| l.starts_with(&format!("#{}=#", m + 1))), "{name}: #{} does not copy the deviation", m + 1);
        }
        assert!(lines.contains(&"(RESULTS ARE NOT WRITTEN TO A FILE ON THIS CONTROL)"), "{name}: the summary does not say where the results go");
        let m30 = lines.iter().position(|l| *l == "M30").expect("M30");
        assert!(title + 1 + want.len() < m30, "{name}: the summary ends before M30");
    }
}

/// The measure-only stops removed, as an operator resuming each check:
/// the model halts on one (`#3006` / `M00`), and the run must reach the
/// results after it. As `resumed()` in `probe_g10_l20/summary.rs`, which
/// strips the model's `M0`.
fn resumed(prog: &str, mazak: bool) -> String {
    prog.lines()
        .filter(|l| if mazak { *l != "M00" } else { !l.starts_with("#3006=1(CHECK") })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The part of the fixtures: a bore, centre (30, 30), radius 8 (the
/// recorded walls at 22 / 38), top Z20, and the face at Z20 elsewhere;
/// the part sits at its model position moved by `shift` (the work
/// offsets are zero, so the physical tip is the program point).
fn material(shift: [f64; 3]) -> impl Fn([f64; 3]) -> bool {
    move |p: [f64; 3]| {
        let c = [p[0] - shift[0], p[1] - shift[1], p[2] - shift[2] + BALL_R];
        let rho = ((c[0] - 30.0).powi(2) + (c[1] - 30.0).powi(2)).sqrt();
        rho > 10.0 - BALL_R && c[2] - 20.0 < BALL_R
    }
}

fn run(prog: &str, shift: [f64; 3]) -> macro_b::Run {
    macro_b::run(prog, [false; 3], [[0.0; 3]; 6], &material(shift)).unwrap_or_else(|e| panic!("{e}\n{prog}"))
}

/// In tolerance: the run reaches `M30` with all four results kept - each
/// measured trip its nominal (the face at Z20, the bore centre at 30) and
/// each deviation near zero.
#[test]
fn in_tolerance_the_program_ends_with_its_results_kept() {
    for (name, cps) in family() {
        let prog = resumed(&post(cps), name == "mazak");
        let run = run(&prog, [0.0; 3]);
        assert_eq!(run.stop, Stop::End, "{name}:\n{prog}");
        let want = [20.0, 30.0, 30.0, 20.0];
        for (r, &nom) in want.iter().enumerate() {
            let (m, d) = (500 + 2 * r, 501 + 2 * r);
            let meas = *run.vars.get(&(m as u32)).unwrap_or_else(|| panic!("{name}: #{m} is not kept: {:?}", run.vars));
            let dev = *run.vars.get(&(d as u32)).unwrap_or_else(|| panic!("{name}: #{d} is not kept: {:?}", run.vars));
            assert!((meas - nom).abs() < 0.01, "{name} R{}: measured {meas}, wants {nom}", r + 1);
            assert!(dev.abs() < 0.01, "{name} R{}: deviation {dev}", r + 1);
        }
    }
}

/// Out of tolerance: the part stands 1 mm off in X. The bore's X result
/// alarms (`#3000=1`, Mazak `#3000=21`) naming the axis; the face result
/// and the failing deviation were kept before the stop, and the results
/// after it are not kept.
#[test]
fn out_of_tolerance_the_alarm_names_the_axis_and_the_earlier_results_are_kept() {
    for (name, cps) in family() {
        let prog = resumed(&post(cps), name == "mazak");
        let run = run(&prog, [1.0, 0.0, 0.0]);
        let alarm = if name == "mazak" { 21 } else { 1 };
        assert_eq!(
            run.stop,
            Stop::Alarm(alarm, "PROBE X OUT OF TOLERANCE".into()),
            "{name}:\n{prog}"
        );
        assert!((run.vars[&500] - 20.0).abs() < 0.01, "{name}: the face is kept: {}", run.vars[&500]);
        assert!(run.vars[&501].abs() < 0.01, "{name}: the face deviation: {}", run.vars[&501]);
        assert!((run.vars[&503] - 1.0).abs() < 0.01, "{name}: the failing deviation is kept: {}", run.vars[&503]);
        assert!(!run.vars.contains_key(&506), "{name}: the results after the stop are not kept");
    }
}

/// #8272 BLOCKER 1: an operation name with comment punctuation cannot
/// break out of a summary comment. `Check ) M98 P9999 (` closes the `(`
/// of the line early; without `clean()` the stray `M98 P9999` is G-code
/// to the controller (the macro-B model refuses it: "M98 is not
/// modelled"). The name is sanitized inside the comment; the run still
/// ends at M30 with the result kept.
#[test]
fn an_operation_name_cannot_break_out_of_a_summary_comment() {
    let body = recorded::input("probe_t99_face_none.cnc")
        .lines()
        .skip(1)
        .map(|l| if l.starts_with("PARAM OperationName ") { "PARAM OperationName Check ) M98 P9999 (".to_owned() } else { l.to_owned() })
        .collect::<Vec<_>>()
        .join("\n");
    let stream = format!("; HSMW-CNC v1\n{body}\n");
    for (name, cps) in family() {
        let out = engine::run_with(cps, &Value::Null, &stream, &Value::Null).expect("post");
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
        let prog = out.program;
        let title = prog.lines().position(|l| l.starts_with("(SUMMARY OF")).unwrap_or_else(|| panic!("{name}: no summary:\n{prog}"));
        let line = prog.lines().nth(title + 1).expect("a summary line");
        // The name is cleaned inside the comment: it carries no delimiter
        // of its own, and the line still opens and closes as one comment.
        assert!(line.starts_with("(R1 ") && line.ends_with(')'), "{name}: {line:?}");
        assert!(line.contains("Check M98 P9999") || line.to_uppercase().contains("CHECK M98 P9999"), "{name}: {line:?}");
        // And the controller model runs the program to the end: the stray
        // M98 is gone with the sanitized name.
        let run = run(&resumed(&prog, name == "mazak"), [0.0; 3]);
        assert_eq!(run.stop, Stop::End, "{name}:\n{prog}");
    }
}

/// #8272 BLOCKER 2: on haas the kept pairs (#500-#999) must not land on
/// the operation's own result or trip variables. `probeResultVar = 500`
/// would keep the first result in #500-#501 while the first deviation is
/// written to #500 as well: the kept write replaces the deviation before
/// the tolerance test reads it (a false alarm or a missed one). The post
/// refuses by name instead; the defaults still post.
#[test]
fn haas_refuses_a_kept_pair_over_its_result_or_trip_variables() {
    let body = recorded::input("probe_t99_face_none.cnc").lines().skip(1).collect::<Vec<_>>().join("\n");
    let stream = format!("; HSMW-CNC v1\n{body}\n");
    let e = engine::run_with(HAAS, &Value::Null, &stream, &json!({ "probeResultVar": 500 })).expect_err("the kept pair over the deviation");
    assert!(e.to_string().contains("over the result variables #500-#500"), "{e}");
    let e = engine::run_with(HAAS, &Value::Null, &stream, &json!({ "probeTouchVar": 500 })).expect_err("the kept pair over the trip");
    assert!(e.to_string().contains("over the trip variables #500-#502"), "{e}");
    // The defaults still post: the check refuses an overlap only.
    let out = engine::run_with(HAAS, &Value::Null, &stream, &Value::Null).expect("post");
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}