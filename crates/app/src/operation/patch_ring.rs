//! #6366: a tangent-faces pick whose outline crosses itself is refused by
//! name. Provenance: our own refusal text over `Region::new`'s contract
//! (a loop that crosses itself bounds nothing); no outside source.

use super::*;

/// [`push_loop`] for one boundary ring of a picked smooth patch, after a
/// check that the ring bounds something. A double-click takes every tangent
/// face round the click (#5890): on a plate that is the top, its fillets and
/// its walls, and the projected outline can cross itself. The refusal then
/// names that cause and the fix, where the generator would only say that a
/// loop crosses itself. Only a tangent band gets that text (`is_band`): a
/// single curved face has no flat face to click, so its crossing outline
/// keeps the plain refusal from `push_loop`. `is_band` runs only on a crossing.
pub(super) fn push_patch_ring(
    label: &str,
    is_band: impl FnOnce() -> bool,
    pts: Vec<Point2>,
    loops: &mut Vec<Loop>,
    rims: &mut Vec<Vec<(i64, i64)>>,
) -> Result<(), GenError> {
    if let Ok(ring) = Loop::new(pts.clone())
        && ring.crosses_itself() == Ok(true)
        && is_band()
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

    #[test]
    fn a_single_curved_face_that_crosses_itself_keeps_the_plain_refusal() {
        let (mut loops, mut rims) = (Vec::new(), Vec::new());
        let e = push_patch_ring("Face 1", || false, bowtie(), &mut loops, &mut rims).expect_err("crosses itself");
        let why = format!("{e:?}");
        assert!(why.contains("crosses itself"), "{why}");
        assert!(!why.contains("click once on the flat face"), "a single face has no flat face to click: {why}");
    }

    #[test]
    fn a_tangent_band_that_crosses_itself_names_the_flat_face() {
        let (mut loops, mut rims) = (Vec::new(), Vec::new());
        let e = push_patch_ring("Face 1", || true, bowtie(), &mut loops, &mut rims).expect_err("crosses itself");
        assert!(format!("{e:?}").contains("click once on the flat face"));
    }
}
