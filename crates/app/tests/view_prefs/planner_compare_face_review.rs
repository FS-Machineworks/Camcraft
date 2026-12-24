//! #4885: the jobs of the hostile read of the page (B1 to B5), each as a job in numbers. V2 must refuse each by
//! name, or plan it clean by the independent measure (real tool assembly, real stock, steel boxes). A job that V2
//! plans and the measure faults is a finding of the read that is true.
//! Provenance: our own tests, specced from the review of the page.

use super::planner_compare::Planned;
use super::planner_compare_face::{Cutter, Fix, measure, under};
use super::planner_compare_face_cases::with_jaw;

const EM6: Cutter = Cutter::Mill("EM-0600-4FL");
const EM8: Cutter = Cutter::Mill("EM-0800-4FL");

/// V2 refuses `f` by name, or plans it and the measure (with the `jaws`) is clean. Returns the line for the log.
fn refused_or_clean(label: &str, f: &Fix, planned: Planned, jaws: Vec<[f64; 6]>) -> String {
    match planned {
        Planned::Refused(why) => format!("{label}: refused: {why}"),
        Planned::Path(p) => {
            let job = measure::Job { jaws, ..f.measure_job() };
            let r = measure::measure(&p.moves, &job);
            assert!(r.ok(&job), "{label}: V2 planned it and the measure is red: {}", r.line(&job));
            format!("{label}: planned, clean")
        }
    }
}

#[test]
fn b1_an_edited_indexable_diameter_is_not_proved_with_the_smaller_disc() {
    let f = Fix { cut: Some(5.0), clear: Some(20.0), step: Some(24.0), one_level: true, diameter: Some(50.0), ..Fix::new(80.0, 47.0, 10.0, Cutter::FaceMill) };
    eprintln!("{}", refused_or_clean("B1", &f, under(&f, true), Vec::new()));
}

#[test]
fn b2_the_stock_is_an_obstacle_for_the_shank_and_the_holder() {
    let f = Fix { cut: Some(10.0), clear: Some(80.0), step: Some(3.0), one_level: true, ..Fix::new(40.0, 40.0, 70.0, EM6) };
    eprintln!("{}", refused_or_clean("B2", &f, under(&f, true), Vec::new()));
}

#[test]
fn b3_a_round_bar_lying_down_is_not_box_stock() {
    let f = Fix { round: true, lying: true, cut: Some(39.0), clear: Some(60.0), step: Some(3.0), top: Some(40.0), stepdown: Some(0.5), ..Fix::new(40.0, 40.0, 40.0, EM6) };
    let Planned::Refused(why) = under(&f, true) else { panic!("B3: V2 planned a round bar as a box") };
    eprintln!("B3: refused: {why}");
}

#[test]
fn b4_steel_inside_the_stock_rectangle_is_judged() {
    let f = Fix { part_top: Some(20.0), ..Fix::new(40.0, 40.0, 22.0, EM6) };
    let jaw = [-4.0, -19.0, 22.0, 4.0, -15.0, 28.0];
    let (planned, _) = with_jaw(&f, [jaw[0], jaw[1], jaw[2]], [jaw[3], jaw[4], jaw[5]], true);
    eprintln!("{}", refused_or_clean("B4", &f, planned, vec![jaw]));
}

#[test]
fn b5_a_cut_under_the_stock_bottom_is_refused() {
    let f = Fix { cut: Some(-1.0), clear: Some(12.0), step: Some(4.0), one_level: true, ..Fix::new(80.0, 50.0, 2.0, EM8) };
    let Planned::Refused(why) = under(&f, true) else { panic!("B5: V2 planned a cut under the stock bottom") };
    eprintln!("B5: refused: {why}");
}
