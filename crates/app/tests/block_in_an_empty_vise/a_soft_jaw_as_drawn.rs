//! #9966, the decision of 2026-12-31 on the failed audit: the hold by the old sizes of an imported
//! block goes away only where each soft jaw of the setup is drawn against the face of a jaw of the
//! vise. There the drawing is the machine. A soft jaw that is drawn short of its jaw, or into it,
//! stands at another place on the machine, so the findings stay those of the sizes, word for word.
//! Provenance: our own fixtures over plain vise practice; the jobs are those of the audit and of
//! the reviews of #9983.

use super::by_the_sizes::{as_before, said};
use super::imported_and_elsewhere::{soft, solid};
use super::imported_shapes::one_vise_open;
use super::*;

/// How far the soft jaws of the audit are drawn short of the jaw of the vise.
const SHORT: [f64; 4] = [0.5, 3.0, 10.0, 15.0];

/// The steel of the audit is from X148.5 to X168.5, on the bed.
const STEEL: [f64; 2] = [148.5, 168.5];

/// One vise with its jaw faces at Y42 and Y-42, and a block that is 10 mm in the - jaw by its sizes.
fn held_by_the_sizes() -> (Job, String) {
    let mut j = one_vise_open(84.0);
    let name = j.block([20.0, 20.0, 20.0], spot(83.5, -42.0, 0.0, 0.0));
    j.held(&name, 10.0, "a jaw", "by its sizes");
    (j, name)
}

/// The mesh of that block from `lo` to `hi`, as seen from the middle of the vise.
fn shape(lo: [f64; 3], hi: [f64; 3]) -> Vec<camcraft_app::geometry::Triangle> {
    let own = |[x, y, z]: [f64; 3]| [x + 45.0, y + 42.0, z];
    solid(own(lo), own(hi))
}

/// Far from each fixture.
fn far() -> Vec<camcraft_app::geometry::Triangle> {
    shape([-10.0, 500.0, 0.0], [10.0, 520.0, 20.0])
}

/// The soft jaws `jaws` stand in the vise, then `more` comes into the setup and the real shape is
/// `real`. `held`: the findings stay as they were. Else there is no hold and the job posts.
fn job(jaws: &[(f64, Location)], more: impl Fn(&mut Job), real: Vec<camcraft_app::geometry::Triangle>, held: bool, case: &str) {
    let (mut j, name) = held_by_the_sizes();
    for (width, at) in jaws {
        j.insert(&soft(*width), *at);
    }
    more(&mut j);
    let before = said(&j);
    if held {
        as_before(&mut j, &name, real, &before, case);
    } else {
        j.import_over(&name, real);
        j.silent(case);
        j.posts(AWAY, case);
    }
}

/// A soft jaw 125 x 20 x 20 at the + jaw, `short` of it.
fn plus(short: f64) -> (f64, Location) {
    (125.0, spot(128.5, 22.0 - short, 0.0, 0.0))
}

/// Eight jobs of the audit: a plain fixture fills the gap behind the soft jaw, or stands in the
/// middle of it, 0.4 of its width.
#[test]
fn a_plain_fixture_behind_a_soft_jaw_that_is_drawn_short_does_not_post() {
    for short in SHORT {
        for part in [1.0, 0.4] {
            let (mid, half) = (42.0 - 0.5 * short, 0.5 * part * short);
            let steel = |j: &mut Job| drop(j.plain([STEEL[0], mid - half, 0.0], [STEEL[1], mid + half, 20.0]));
            job(&[plus(short)], steel, far(), true, &format!("{short} short, {part} of the gap"));
        }
    }
}

/// Two jobs of the audit: a second soft jaw fills the gap.
#[test]
fn a_second_soft_jaw_behind_one_that_is_drawn_short_does_not_post() {
    for short in [10.0, 15.0] {
        let what = Accessory::SoftJaw { width: 20.0, height: 20.0, thickness: short, spec: JawSpec::default() };
        let steel = |j: &mut Job| drop(j.insert(&what, spot(158.5, 42.0 - short, 0.0, 0.0)));
        job(&[plus(short)], steel, far(), true, &format!("{short} short"));
    }
}

/// The four jobs of the second review: the real shape of the block itself is in the gap.
#[test]
fn an_imported_block_behind_a_soft_jaw_that_is_drawn_short_does_not_post() {
    for short in SHORT {
        job(&[plus(short)], |_| {}, shape([20.0, 42.0 - short, 0.0], [40.0, 42.0, 20.0]), true, &format!("{short} short"));
    }
}

/// With nothing in the gap the soft jaw alone keeps the hold: drawn short of its jaw, or 3 mm in it.
/// Against its jaw, on each side, the job posts. A touch is up to 0.02 mm.
#[test]
fn only_a_soft_jaw_that_is_drawn_against_its_jaw_lets_the_job_post() {
    for (off, held) in [(3.0, true), (0.5, true), (0.03, true), (0.015, false), (0.0, false), (-0.015, false), (-0.03, true), (-3.0, true)] {
        job(&[plus(off)], |_| {}, far(), held, &format!("the + jaw, {off} short"));
        // The soft jaw of the - jaw has its place, or both of them.
        let minus = |off: f64| (60.0, spot(140.0, -22.0 + off, 0.0, 180.0));
        job(&[minus(off)], |_| {}, far(), held, &format!("the - jaw, {off} short"));
        job(&[plus(0.0), minus(off)], |_| {}, far(), held, &format!("one against its jaw, one {off} short"));
    }
}

/// A soft jaw that has its back at the height of the face of the jaw, but not against that jaw: its
/// clamping face is there, it is beside the vise, over the jaw, out of square, or elsewhere. Or it is
/// against that jaw, upside down or on its side, and only one of the two readers knows it.
#[test]
fn a_soft_jaw_that_is_at_no_jaw_keeps_the_hold() {
    let top = sized(CENTRED, 84.0).jaw_height;
    let leaning = Location { pos: Point3::new(128.5, 22.0, 0.0), rot: quat_from_axis_angle(0, 1.0_f64.to_radians()) };
    // Its back is on the face of the jaw in these two, and `soft::in_the_jaws` does not find it.
    let over = |z: f64, deg: f64| Location { pos: Point3::new(128.5, 22.0, z), rot: quat_from_axis_angle(1, deg.to_radians()) };
    for (case, at, held) in [
        ("against the jaw", spot(128.5, 22.0, 0.0, 0.0), false),
        ("the other way round", spot(128.5, 42.0, 0.0, 180.0), true),
        ("its back at the face, and its body in the jaw", spot(128.5, 62.0, 0.0, 180.0), true),
        ("beside the vise", spot(328.5, 22.0, 0.0, 0.0), true),
        ("over the jaw", spot(128.5, 22.0, top, 0.0), true),
        ("out of square", spot(128.5, 22.0, 0.0, 1.0), true),
        ("leaning", leaning, true),
        ("upside down", over(20.0, 180.0), true),
        ("on its side", over(30.0, 90.0), true),
        ("elsewhere", spot(700.0, 300.0, 0.0, 0.0), true),
    ] {
        job(&[(60.0, at)], |_| {}, far(), held, case);
    }
}

/// A low soft jaw that is on its side or upside down has its frame under the top of the jaw, so
/// `soft::in_the_jaws` finds it. That rule reads the width as the size along the vise, and the height as
/// the size up from the frame. So it also finds one that is beside the vise, or under its floor. The
/// real corners say that it is at no jaw (`off_its_jaw`), and the hold stays.
#[test]
fn a_low_soft_jaw_beside_the_jaw_or_under_it_keeps_the_hold() {
    let about_y = |x: f64, z: f64, deg: f64| Location { pos: Point3::new(x, 22.0, z), rot: quat_from_axis_angle(1, deg.to_radians()) };
    // The vise ends at X191. On its side the soft jaw is 10 mm along the vise and 30 mm high.
    for (case, width, height, at, held) in [
        ("on its side, against the jaw", 30.0, 10.0, about_y(180.0, 15.0, 90.0), false),
        ("on its side, beside the vise", 30.0, 10.0, about_y(192.0, 15.0, 90.0), true),
        ("upside down, against the jaw", 60.0, 12.0, about_y(128.5, 12.0, 180.0), false),
        ("upside down, under the floor", 60.0, 12.0, about_y(128.5, -1.0, 180.0), true),
    ] {
        let (mut j, name) = held_by_the_sizes();
        j.insert(&Accessory::SoftJaw { width, height, thickness: 20.0, spec: JawSpec::default() }, at);
        let before = said(&j);
        if held {
            as_before(&mut j, &name, far(), &before, case);
        } else {
            j.import_over(&name, far());
            j.silent(case);
            j.posts(AWAY, case);
        }
    }
}

/// Behind a soft jaw that is wider than the vise there is room at its end. The soft jaw is drawn
/// 0.015 mm short, a touch, and the steel is 0.015 mm in its back, a touch too. On the machine that
/// is 0.03 mm, and the job stays held. The rule for known sizes, asked one more time with the box
/// (`by_the_old_rule`), holds the real shape of the block. It has no word of the room behind a
/// soft jaw, so it holds a clear one there as well. A plain fixture is free with one touch.
///
/// The last rows are the four jobs of the review of 2026-12-31. The soft jaw is upside down with its
/// frame at the top of the vise jaw, and that rule does not find it (`soft::in_the_jaws`). So the
/// setup is read by the sizes, word for word. One that is 12 mm high is found, and it is read.
#[test]
fn two_touches_in_a_row_are_steel_in_steel() {
    for (short, into, held) in [(0.015, 0.015, true), (0.0, 0.015, false), (0.015, 0.0, false), (-0.015, -0.015, false)] {
        for block in [true, false] {
            let case = format!("{short} short, {into} in its back, a block {block}");
            let (mut j, name) = held_by_the_sizes();
            let jaw = j.insert(&soft(250.0), spot(128.5, 22.0 - short, 0.0, 0.0));
            let (lo, hi) = ([80.0, 42.0 - short - into, 0.0], [100.0, 60.0, 20.0]);
            if block {
                j.import_over(&name, shape(lo, hi));
                j.still_held(&[&format!("the block '{name}' stands "), &format!(" mm in the soft jaw '{jaw}'")], &case);
                continue;
            }
            j.import_over(&name, far());
            let other = j.plain([lo[0] + 128.5, lo[1], lo[2]], [hi[0] + 128.5, hi[1], hi[2]]);
            if held {
                j.still_held(&[&format!("the soft jaw '{jaw}' stands 0.030 mm in the box round the fixture '{other}'")], &case);
            } else {
                j.silent(&case);
                j.posts(AWAY, &case);
            }
        }
    }
    for touch in [0.015, 0.0195] {
        // Short of its jaw with the shape in its back, or in its jaw with the shape in its face.
        for (short, y) in [(touch, [42.0 - 2.0 * touch, 60.0]), (-touch, [5.0, 22.0 + 2.0 * touch])] {
            for (upside_down, height) in [(false, 20.0), (true, 20.0), (true, 12.0)] {
                let case = format!("{short} short, the shape from Y{} to Y{}, {height} high, upside down {upside_down}", y[0], y[1]);
                let (mut j, name) = held_by_the_sizes();
                let mut at = spot(128.5, 22.0 - short, 0.0, 0.0);
                if upside_down {
                    (at.pos.z, at.rot) = (height, quat_from_axis_angle(1, 180.0_f64.to_radians()));
                }
                let jaw = j.insert(&Accessory::SoftJaw { width: 250.0, height, thickness: 20.0, spec: JawSpec::default() }, at);
                let before = said(&j);
                let real = shape([80.0, y[0], 0.0], [100.0, y[1], 20.0]);
                if upside_down && height == 20.0 {
                    as_before(&mut j, &name, real, &before, &case);
                } else {
                    j.import_over(&name, real);
                    j.still_held(&[&format!("the block '{name}' stands "), &format!(" mm in the soft jaw '{jaw}'")], &case);
                }
            }
        }
    }
}
