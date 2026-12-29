//! #9675, #9642: the good drawings beside `surround_same`, each in all its forms. Some keep their Auto
//! side, and some are refused because no proof covers them.
//! Provenance: hand-built sketches of our own.

use super::common::*;
use super::surround::{cross, path, with};
use super::surround_same::{plate, same, same_with};

const NONE: [&str; 0] = [];

/// The kinds of good drawings that are refused because no proof covers them. An explicit side is
/// the way out. A change here changes what the user sees.
#[test]
fn good_drawings_without_a_proof_are_refused() {
    let good = || with(plate(vec![]), [circle("hole", 60.0, 45.0, 8.0)]);
    // Four holes that share their centre lines, and a bore between them.
    let bolts = |over: f64| {
        let (a, b) = (30.0 - over, 90.0 + over);
        let mut input = good();
        for (x, y) in [(30.0, 30.0), (90.0, 30.0), (30.0, 60.0), (90.0, 60.0)] {
            input.push(circle("bolt", x, y, 4.0));
        }
        input.extend([
            line("marks", a, 30.0, b, 30.0),
            line("marks", a, 60.0, b, 60.0),
            line("marks", 30.0, 30.0 - over, 30.0, 60.0 + over),
            line("marks", 90.0, 30.0 - over, 90.0, 60.0 + over),
        ]);
        input
    };
    for over in [6.0, 10.0, 15.0, 25.0] {
        same_with(&format!("bolts, {over}"), &bolts(over), "hole");
    }
    let bracket = path(
        "d",
        &[(-5.0, 91.0), (-5.0, 99.0), (125.0, 99.0), (125.0, 91.0)],
    );
    same_with("wide dimension", &with(good(), bracket), "plate");
    let loose = [
        line("d", 10.0, 95.0, 110.0, 95.0),
        line("d", 125.0, 10.0, 125.0, 80.0),
    ];
    same_with("two loose lines", &with(good(), loose), "plate");
    let slit = path(
        "slit",
        &[(10.0, 40.0), (10.0, 20.0), (110.0, 20.0), (110.0, 40.0)],
    );
    same("open slit", &with(good(), slit), &["hole"]);
    let bends = [
        line("bend", 20.0, 5.0, 20.0, 85.0),
        line("bend", 100.0, 5.0, 100.0, 85.0),
    ];
    same("short bends", &with(good(), bends), &["hole"]);
}

/// A line has no inside, so one loose line takes no Auto side away, as a line that is cut open does
/// not. This is the known limit too: one straight side that is left of an outline looks the same.
#[test]
fn one_loose_line_makes_no_outline() {
    let hole = || circle("hole", 60.0, 45.0, 8.0);
    let whole = line("open", 20.0, 10.0, 100.0, 10.0);
    same(
        "in a plate",
        &with(plate(vec![whole.clone()]), [hole()]),
        &NONE,
    );
    same("beside a hole", &[whole, hole()], &NONE);
    let beside = line("open", 0.0, 100.0, 120.0, 100.0);
    same(
        "beside a plate",
        &with(plate(vec![beside]), [hole()]),
        &NONE,
    );
    let dashes = [(20.0, 30.0), (60.0, 65.0), (66.0, 100.0)];
    let dashes = dashes.map(|(a, b)| line("open", a, 10.0, b, 10.0));
    same("dashes", &with(plate(dashes.to_vec()), [hole()]), &NONE);
}

/// A plate beside one loose corner of two lines, and the line of one of them goes through the plate.
/// In an outline without an inner corner, all that is inside stands on one side of each side.
#[test]
fn a_plate_across_the_line_of_one_loose_corner_is_sure() {
    let good = || with(plate(vec![]), [circle("hole", 60.0, 45.0, 8.0)]);
    let corner = |y: f64| path("open", &[(200.0, y), (230.0, y), (230.0, y + 30.0)]);
    same("across", &with(good(), corner(20.0)), &NONE);
    // The plate stands in the angle of the corner, so the corner can be what is left round it.
    same(
        "in the angle",
        &with(good(), corner(-10.0)),
        &["hole", "plate"],
    );
    // One more loose line, and the proof does not hold.
    let more = [line("open", 200.0, 95.0, 215.0, 95.0)];
    let input = with(with(good(), corner(20.0)), more);
    same("a corner and a line", &input, &["hole", "plate"]);
    // A gap in the corner, and the proof does not hold.
    let gap = [
        line("open", 200.0, 20.0, 227.0, 20.0),
        line("open", 230.0, 23.0, 230.0, 50.0),
    ];
    same("an open corner", &with(good(), gap), &["hole", "plate"]);
    // A circle on a side of the corner is not beside the corner.
    let on = [circle("on", 230.0, 35.0, 3.0)];
    let input = with(corner(20.0), on);
    same("a circle on a side", &input, &["on"]);
}

/// The good drawings with a proof, in each form.
#[test]
fn good_drawings_with_a_proof_are_sure() {
    let good = || with(plate(vec![]), [circle("hole", 60.0, 45.0, 8.0)]);
    same("no mark", &good(), &NONE);
    same("mark", &with(good(), cross(60.0, 45.0, 12.0)), &NONE);
    // The centre lines of the plate and of the hole.
    let long = [
        line("marks", -6.0, 45.0, 126.0, 45.0),
        line("marks", 60.0, -6.0, 60.0, 96.0),
    ];
    same("centre lines", &with(good(), long), &NONE);
    let bends = [
        line("bend", 20.0, 0.5, 20.0, 89.5),
        line("bend", 0.0, 70.0, 120.0, 70.0),
    ];
    same("bends", &with(good(), bends), &NONE);
    let above = path(
        "d",
        &[(0.0, 91.0), (0.0, 99.0), (120.0, 99.0), (120.0, 91.0)],
    );
    let beside = path("d", &[(-1.0, 0.0), (-9.0, 0.0), (-9.0, 90.0), (-1.0, 90.0)]);
    same("two dimensions", &with(with(good(), above), beside), &NONE);
    let again = path("again", &[(120.0, 0.0), (0.0, 0.0), (0.0, 90.0)]);
    // The hole stands away from the two sides. Near them the first reading (`cover`) refuses it when the
    // sides are drawn in halves.
    let input = plate(vec![circle("hole", 100.0, 70.0, 8.0)]);
    same("sides drawn again", &with(input, again), &NONE);
}
