//! #6021: the scoped stamp salt of the swarf kinds. Their ruled pose is
//! stated only with its flank proved in air, so a Swarf or Advanced Swarf
//! cache saved before can hold a flank in a twisted blade: it reads Stale
//! once and the post refuses it until the op is generated again. No other
//! kind's stamp moves. Provenance: our own staleness design (`stamp`), the
//! #5681 / #5766 scoped-salt pattern.

use super::*;

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved before the salt did.
    static SKIP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip() -> bool {
    SKIP.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip() -> bool {
    false
}

/// The salt `params` carries, if any: the swarf kinds only. #6264: a
/// swarf cache saved before its rapid turns were lifted by the tool's
/// reach reads Stale too.
pub(super) fn salt(params: &OpParams) -> Option<&'static [u8]> {
    let swarf = matches!(params, OpParams::Swarf { .. } | OpParams::AdvancedSwarf { .. });
    (swarf && !skip()).then_some(b"swarf-ruled-flank-6021-rapid-reach-6264".as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, History, SetStock};
    use crate::operation::Height;
    use crate::path_picks::PathPicks;
    use crate::stock::StockShape;
    use crate::tools::catalog;

    #[test]
    fn the_6021_salt_moves_a_swarf_stamp_only() {
        let world = crate::world::new_world();
        let mut h = History::default();
        h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 35.0 }, Default::default()).expect("stock"));
        let t = catalog().into_iter().find(|(n, _)| *n == "EM-0600-4FL").map(|(_, t)| t).expect("catalog");
        h.execute(&world, AddTool::new(&world, "EM", t).expect("tool"));
        let (clearance_z, top_z, bottom_z) = (Height::fixed(60.0), Height::fixed(30.0), Height::fixed(10.0));
        let swarf = OpParams::Swarf {
            tolerance: 0.05, chord_tolerance: None, stepover: None, clearance_z, retract_z: None, top_z, bottom_z,
            feed: 1200.0, plunge_feed: 300.0, climb: true, lead_deg: 0.0, lag_deg: 0.0, max_tilt_deg: 90.0,
            picks: PathPicks::default(),
        };
        let advanced = OpParams::AdvancedSwarf {
            tolerance: 0.05, chord_tolerance: None, stepover: None, clearance_z, retract_z: None, top_z, bottom_z,
            feed: 1200.0, plunge_feed: 300.0, climb: true, lead_deg: 0.0, lag_deg: 0.0, max_tilt_deg: 90.0,
            passes: 2, picks: PathPicks::default(),
        };
        let face = OpParams::Face {
            holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 4.0,
            clearance_z, cut_z: Height::fixed(32.0), top_z: None, stepdown: None,
            feed: 1200.0, plunge_feed: 300.0, climb: true, picks: Default::default(),
        };
        let stamp = |p: &OpParams, before: bool| {
            SKIP.with(|c| c.set(before));
            let s = current_stamp(&world, "EM", &SrcRef::Stock, p, "Op", None);
            SKIP.with(|c| c.set(false));
            s.expect("digest")
        };
        assert_ne!(stamp(&swarf, false), stamp(&swarf, true), "a Swarf cache saved before reads Stale");
        assert_ne!(stamp(&advanced, false), stamp(&advanced, true), "an Advanced Swarf cache saved before reads Stale");
        assert_eq!(stamp(&face, false), stamp(&face, true), "a Face keeps its stamp");
    }
}
