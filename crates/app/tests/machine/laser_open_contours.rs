//! #9675, #9642: a Laser Profile reads the side of a picked ring from the drawing, so it asks while
//! a contour of the drawing is open. It has no side for one ring: the way out is the drawing. An
//! open contour that is picked by itself and that the ring holds is stated, and that ring is cut.
//! Gate map: covers app::operation (dxf_outline, laser_sketch).
//! Provenance: our own tests over our own made-up drawings.

#[path = "../common/open_contours.rs"]
mod open_contours;

use super::*;
use open_contours::{beside_a_large_sheet, broken, good_with_lines, hatch_only, met_corners};

const ASKS: [&str; 4] = [
    "cannot determine inside vs outside automatically", "a contour that is not closed", "Close the gap in the drawing",
    "A laser profile has no side for one chain",
];

fn refuses(tag: &str, made: Result<camcraft_app::cl::Toolpath, String>) {
    let why = made.err().unwrap_or_else(|| panic!("{tag}: the ring is cut"));
    for text in ASKS {
        assert!(why.contains(text), "{tag}: '{text}' is not in: {why}");
    }
}

#[test]
fn a_picked_ring_beside_an_open_contour_asks_and_the_closed_drawing_is_cut() {
    let jobs = broken().into_iter().chain(met_corners()).chain(good_with_lines()).chain([beside_a_large_sheet("sheet-900", 4.0, 30, 1000)]);
    for job in jobs {
        let (world, mut h) = doc_of(&job.open);
        refuses(job.tag, cut_picks(&world, &mut h, vec![layer("ring")]));
        let (world, mut h) = doc_of(&job.closed);
        // A hole is cut with its outline: the laser reads the side from the rings that it cuts.
        let picks = if job.hole { vec![layer("ring"), layer("window")] } else { vec![layer("ring")] };
        let p = cut_picks(&world, &mut h, picks).unwrap_or_else(|e| panic!("{}: {e}", job.tag));
        let [x, y, r] = job.ring;
        let (cx, cy) = (x + AT.0, y + AT.1);
        // The hole is the first cut. Half of the kerf of 0.2 mm stands on the waste side.
        let run = &cuts(&p)[0];
        let (near, far) = run.iter().map(|q| (q.0 - cx).hypot(q.1 - cy)).fold((f64::INFINITY, 0.0_f64), |(lo, hi), d| (lo.min(d), hi.max(d)));
        let right = if job.hole { (far - r + 0.1).abs() < 0.01 } else { (near - r - 0.1).abs() < 0.01 };
        assert!(right, "{}: a ring of radius {r} is cut from {near} to {far}", job.tag);
    }
}

/// Slits that are picked by themselves are stated runs. The outline holds them all, so it is cut.
/// A hole beside the slits does not hold them, so it asks.
#[test]
fn an_outline_that_holds_the_picked_slits_is_cut_and_a_hole_beside_them_asks() {
    let hole = square(18.0, 22.0).replace("cut", "holes");
    let (world, mut h) = dxf_doc(&(slits() + &hole));
    let with = |world: &World, name: &str| [open_runs(world), vec![layer(name)]].concat();
    let picks = with(&world, "cut");
    let p = cut_picks(&world, &mut h, picks).expect("the outline and the slits");
    assert_eq!((upright(&p).len(), cuts(&p).len()), (4, 5));
    let picks = with(&world, "holes");
    refuses("hole", cut_picks(&world, &mut h, picks));
    // One slit is not picked, so nothing states it.
    let mut picks = with(&world, "cut");
    picks.remove(0);
    refuses("slit", cut_picks(&world, &mut h, picks));
    // A line that crosses the outline is not held by it.
    let (world, mut h) = dxf_doc(&path_of(&[(30.0, 20.0), (50.0, 20.0)]));
    let picks = with(&world, "cut");
    refuses("across", cut_picks(&world, &mut h, picks));
}

/// #10168: the outline is only a HATCH, so the hole is the outermost ring. The whole profile asks
/// too. A laser has no side to state, so the text offers none. A fill in a drawn plate asks nothing.
#[test]
fn a_hole_in_an_outline_that_is_only_a_hatch_asks() {
    let job = hatch_only();
    for picks in [vec![layer("ring")], Vec::new()] {
        let make = |dxf: &str, picks: Vec<GeoSel>| {
            let (world, mut h) = doc_of(dxf);
            if picks.is_empty() {
                return GenerateOperation::new(&world, "Laser1").map(|made| { h.execute(&world, made); path(&world) }).map_err(|e| e.to_string());
            }
            cut_picks(&world, &mut h, picks)
        };
        let why = make(&job.open, picks.clone()).expect_err("asks");
        for text in ["cannot determine inside vs outside automatically", "a HATCH on layer 'fill'", "a laser profile has no side for one chain"] {
            assert!(why.contains(text), "'{text}' is not in: {why}");
        }
        assert!(!why.contains("Inside or Outside"), "{why}");
        let with_outline = if picks.is_empty() { picks } else { [picks, vec![layer("outer")]].concat() };
        let made = make(&job.closed, with_outline).expect("the plate with a fill");
        let [x, y, r] = job.ring;
        let far = cuts(&made)[0].iter().map(|q| (q.0 - x - AT.0).hypot(q.1 - y - AT.1)).fold(0.0, f64::max);
        assert!((far - r + 0.1).abs() < 0.01, "the kerf stands in the hole: {far}");
    }
}
