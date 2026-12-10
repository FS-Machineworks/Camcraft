//! #6366: a tangent-faces pick whose outline crosses itself is refused by
//! name. Provenance: our own refusal text over `Region::new`'s contract
//! (a loop that crosses itself bounds nothing); no outside source.

use super::*;

/// [`push_loop`] for one boundary ring of a picked smooth patch, after a
/// check that the ring bounds something. A double-click takes every tangent
/// face round the click (#5890): on a plate that is the top, its fillets and
/// its walls, and the projected outline can cross itself. The refusal then
/// names that cause and the fix, where the generator would only say that a
/// loop crosses itself.
pub(super) fn push_patch_ring(
    label: &str,
    pts: Vec<Point2>,
    loops: &mut Vec<Loop>,
    rims: &mut Vec<Vec<(i64, i64)>>,
) -> Result<(), GenError> {
    if let Ok(ring) = Loop::new(pts.clone())
        && let Err(e) = Region::new(vec![ring])
        && e.to_string().contains("crosses itself")
    {
        return Err(GenError::Invalid(format!(
            "{label} takes the tangent faces round the click, and their outline seen from above crosses itself: click once on the flat face to pick the planar face alone"
        )));
    }
    push_loop(label, pts, loops, rims)
}
