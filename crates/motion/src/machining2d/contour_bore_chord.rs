//! #8398: the stock law of the bore side's straight ramp chord. A lower
//! level's column is open only along the path that the levels above cut
//! (`contour_bore::column_top`); off it, the core of the pocket stands at
//! the top of the cut. A straight ramp stands only where it meets at most
//! the level's own step of stock at each point.
//! Provenance: our own law (the axial engagement of a flat end mill is the
//! stock it meets above its tip); no vendor material consulted.

use crate::geo2d::Point2;

/// Does the straight ramp `st` at `zf` -> `e` at `z` meet at most `step`
/// mm of stock at each point? `top(q)` is the material's top over a dive
/// at `q`. Read at a pitch of a hundredth of the tool diameter, so a chord
/// that leaves the cut path between two reads strays under that from it.
pub(super) fn chord_within_step(st: Point2, e: Point2, zf: f64, z: f64, step: f64, tool_d: f64, top: impl Fn(Point2) -> f64) -> bool {
    let run = (e.x - st.x).hypot(e.y - st.y);
    let pitch = (tool_d * 0.01).max(0.005);
    let n = (run / pitch).ceil().clamp(1.0, 1e5) as usize;
    (0..=n).all(|k| {
        let t = k as f64 / n as f64;
        let q = Point2::new(st.x + (e.x - st.x) * t, st.y + (e.y - st.y) * t);
        top(q) - (zf + (z - zf) * t) <= step + 1e-9
    })
}

#[cfg(test)]
mod tests {
    use super::chord_within_step;
    use crate::geo2d::Point2;

    const ST: Point2 = Point2 { x: 0.0, y: 0.0 };
    const E: Point2 = Point2 { x: 10.0, y: 0.0 };

    #[test]
    fn a_chord_over_the_floor_above_stands_and_one_over_the_core_does_not() {
        // From the floor above (24.5) down to 24.0: 0.5 mm of stock at the end.
        assert!(chord_within_step(ST, E, 24.5, 24.0, 0.5, 6.0, |_| 24.5));
        // The core at 36.5 anywhere under the chord: 12 mm and more.
        assert!(!chord_within_step(ST, E, 24.5, 24.0, 0.5, 6.0, |q| if q.x > 4.0 && q.x < 6.0 { 36.5 } else { 24.5 }));
    }

    #[test]
    fn the_step_is_a_closed_bound() {
        // Exactly the step at the end stands; a micron more does not.
        assert!(chord_within_step(ST, E, 25.0, 24.0, 1.0, 6.0, |_| 25.0));
        assert!(!chord_within_step(ST, E, 25.0, 24.0, 1.0, 6.0, |_| 25.001));
    }

    #[test]
    fn a_narrow_core_between_the_ends_is_read() {
        // Both ends on the path, a strip of core 0.1 mm wide in the middle:
        // the pitch (0.06 mm for a 6 mm tool) reads it.
        let strip = |q: Point2| if (q.x - 5.03).abs() < 0.05 { 36.5 } else { 24.5 };
        assert!(!chord_within_step(ST, E, 24.5, 24.0, 0.5, 6.0, strip));
    }

    #[test]
    fn a_chord_that_starts_over_the_top_meets_only_its_own_step() {
        // The first level: the chord descends from over the top of the cut.
        assert!(chord_within_step(ST, E, 38.5, 32.5, 4.0, 6.0, |_| 36.5));
        assert!(!chord_within_step(ST, E, 38.5, 32.5, 3.9, 6.0, |_| 36.5));
    }
}
