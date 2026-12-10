//! #6366: a tangent-faces pick whose outline crosses itself is refused by
//! name. Provenance: our own refusal text over `Region::new`'s contract
//! (a loop that crosses itself bounds nothing); no outside source.

use super::*;

/// [`push_loop`] for one boundary ring of a picked smooth patch, after a
/// check that the ring bounds something. A double-click takes every tangent
/// face round the click (#5890): on a plate that is the top, its fillets and
/// its walls, and the projected outline can cross itself. The refusal then
/// names that cause and the fix, where the generator would only say that a
/// loop crosses itself. Only a tangent band gets that text (`band_of`): a
/// single curved face has no flat face to click, so its crossing outline
/// keeps the plain refusal from `push_loop`. The band lookup runs only on a crossing.
pub(super) fn push_patch_ring(
    label: &str,
    band_of: (&feature::Features, feature::PatchId),
    pts: Vec<Point2>,
    loops: &mut Vec<Loop>,
    rims: &mut Vec<Vec<(i64, i64)>>,
) -> Result<(), GenError> {
    if let Ok(ring) = Loop::new(pts.clone())
        && ring.crosses_itself() == Ok(true)
        && feature::tangent_patches(band_of.0).iter().any(|p| p.id == band_of.1 && p.faces.len() > 1)
    {
        return Err(GenError::Invalid(format!(
            "{label} takes the tangent faces round the click, and their outline seen from above crosses itself: click once on the flat face to pick the planar face alone"
        )));
    }
    push_loop(label, pts, loops, rims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bowtie() -> Vec<Point2> {
        [(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)].iter().map(|&(x, y)| Point2::new(x, y)).collect()
    }

    /// Without the band check this outline got the band's text and a click
    /// advice that a single curved face cannot follow. Now the ring goes to
    /// `push_loop` unchanged, and the later region walk refuses it plainly.
    #[test]
    fn a_single_curved_face_that_crosses_itself_is_not_given_the_band_text() {
        let (mut loops, mut rims) = (Vec::new(), Vec::new());
        push_patch_ring("Face 1", (&feature::Features::default(), 7), bowtie(), &mut loops, &mut rims)
            .expect("a non-band ring is not refused here: the region walk refuses a crossing outline");
        assert_eq!(loops.len(), 1);
        assert!(Region::new(loops).expect_err("the outline crosses itself").to_string().contains("crosses itself"));
    }
}
