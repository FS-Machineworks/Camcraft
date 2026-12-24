//! The scoped salt of #8444: a bore-side (or Auto) 2D Contour whose level
//! transitions use `Plunge` after a non-`Plunge` first entry (`entry !=
//! Entry3D::Plunge && transition == Some(Entry3D::Plunge)`) now checks
//! whether `dive_room` and its link to `e2` were opened down to `prev_z`,
//! and dives and pecks at `e2` when the room was not opened
//! (`contour_step`). Caches saved before this fix hold the unpecked room
//! plunge and feed across uncut core under `OpStatus::Ok`, so they must
//! read `Stale` once and refuse to post until regenerated. Every outside 2D
//! Contour, every `Plunge`-entry Contour, every other transition and every
//! other operation keeps its stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the
//! #8267 pattern); no vendor material.

use std::hash::Hasher;

use super::OpParams;
use crate::machining2d::Side;
use crate::machining3d::Entry3D;

/// Whether this op is a bore-side (or Auto) 2D Contour whose level
/// transitions use `Plunge` after a non-`Plunge` first entry.
pub(super) fn applies(params: &OpParams) -> bool {
    matches!(
        params,
        OpParams::Contour { side, entry, links, .. }
            if *side != Side::Outside
                && *entry != Entry3D::Plunge
                && links.transition == Some(Entry3D::Plunge)
    )
}

/// Write the #8444 salt into `h` where [`applies`] holds.
pub(super) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if applies(params) && !skip_salt() {
        h.write(b"contour-bore-plunge-transition-8444");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam (#8444): digest as a document saved before the salt did.
    static SKIP_CONTOUR_BORE_PLUNGE_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_CONTOUR_BORE_PLUNGE_SALT.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip_salt() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, CreateOperation, DxfOptions, GenerateOperation, History, ImportDxf, SetStock};
    use crate::links::{Link, Links};
    use crate::machining2d::Lead;
    use crate::operation::{Height, HeightReference, OpStatus, OpType, SrcRef, current_stamp, seed_params, status_of};
    use crate::stock::StockShape;
    use crate::tools::catalog;

    const TOOL: &str = "EM-1000-4FL";

    const BORE_DXF: &[u8] = b"0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n\
         0\nCIRCLE\n8\nbore\n10\n0\n20\n0\n40\n20\n\
         0\nENDSEC\n0\nEOF\n";

    fn world() -> (flecs_ecs::prelude::World, History) {
        let world = crate::world::new_world();
        let mut h = History::default();
        let stock = StockShape::Box { dx: 80.0, dy: 80.0, dz: 20.0 };
        h.execute(&world, SetStock::new(&world, stock, Default::default()).expect("stock"));
        let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("catalog");
        h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
        let dxf = ImportDxf::from_bytes(&world, None, "bore.dxf", BORE_DXF, &DxfOptions::default()).expect("dxf");
        h.execute(&world, dxf);
        (world, h)
    }

    fn contour(side: Side, entry: Entry3D, transition: Option<Entry3D>) -> OpParams {
        let mut links = Links::PLANAR;
        links.level = Link::Clearance;
        links.transition = transition;
        links.approach.plunge_height = 2.0;
        OpParams::Contour {
            stock_to_leave: 0.0,
            floor_stock: 0.0,
            clearance_z: Height::of(HeightReference::TopOfStock, 10.0),
            retract_z: Height::of(HeightReference::TopOfStock, 5.0),
            top_z: Height::fixed(20.0),
            bottom_z: Height::fixed(14.0),
            stepdown: 3.0,
            feed: 1200.0,
            plunge_feed: 100.0,
            climb: true,
            side,
            lead: Lead::None,
            tolerance: 0.01,
            tab_count: 0,
            tab_width: 5.0,
            tab_height: 1.0,
            entry,
            helix_radius: 1.0,
            blend_turns: false,
            blend_radius: None,
            tilt: None,
            links,
            chain_overrides: Vec::new(),
            picks: Default::default(),
            finish: None,
            finish_feed: None,
        }
    }

    #[test]
    fn only_bore_and_auto_plunge_transition_contours_move_their_stamp() {
        let (world, _) = world();
        let bore = SrcRef::Entity("bore".into());
        let stamp = |p: &OpParams, before: bool| {
            SKIP_CONTOUR_BORE_PLUNGE_SALT.with(|c| c.set(before));
            let s = current_stamp(&world, TOOL, &bore, p, "C", None).expect("digest");
            SKIP_CONTOUR_BORE_PLUNGE_SALT.with(|c| c.set(false));
            s
        };
        for (side, entry, transition) in [
            (Side::Inside, Entry3D::Ramp, Some(Entry3D::Plunge)),
            (Side::Inside, Entry3D::Helix, Some(Entry3D::Plunge)),
            (Side::Inside, Entry3D::Arc, Some(Entry3D::Plunge)),
            (Side::Auto, Entry3D::Ramp, Some(Entry3D::Plunge)),
            (Side::Auto, Entry3D::Helix, Some(Entry3D::Plunge)),
            (Side::Auto, Entry3D::Arc, Some(Entry3D::Plunge)),
        ] {
            let p = contour(side, entry, transition);
            assert!(applies(&p), "{side:?}/{entry:?}/{transition:?} transitions by Plunge after ring entry");
            assert_ne!(stamp(&p, true), stamp(&p, false), "{side:?}/{entry:?}/{transition:?} must read stale");
        }
        for (side, entry, transition) in [
            (Side::Outside, Entry3D::Ramp, Some(Entry3D::Plunge)),
            (Side::Outside, Entry3D::Plunge, None),
            (Side::Inside, Entry3D::Plunge, Some(Entry3D::Plunge)),
            (Side::Inside, Entry3D::Plunge, None),
            (Side::Inside, Entry3D::Ramp, None),
            (Side::Inside, Entry3D::Helix, None),
            (Side::Inside, Entry3D::Plunge, Some(Entry3D::Ramp)),
            (Side::Inside, Entry3D::Plunge, Some(Entry3D::Arc)),
            (Side::Auto, Entry3D::Plunge, None),
            (Side::Auto, Entry3D::Helix, None),
        ] {
            let p = contour(side, entry, transition);
            assert!(!applies(&p), "{side:?}/{entry:?}/{transition:?} must keep its stamp");
            assert_eq!(stamp(&p, true), stamp(&p, false), "{side:?}/{entry:?}/{transition:?} keeps its stamp");
        }
        for kind in [OpType::Pocket, OpType::Face, OpType::Bore] {
            let p = seed_params(kind.ordinal());
            assert_eq!(stamp(&p, true), stamp(&p, false), "{kind:?} keeps its stamp");
        }
    }

    #[test]
    fn a_bore_contour_cache_saved_before_8444_loads_stale_and_refuses_to_post() {
        let (world, mut h) = world();
        let params = contour(Side::Inside, Entry3D::Ramp, Some(Entry3D::Plunge));
        h.execute(&world, CreateOperation::new(&world, "C1", TOOL, SrcRef::Entity("bore".into()), params).expect("create"));
        h.execute(&world, GenerateOperation::new(&world, "C1").expect("generate"));

        let e = crate::model::find_by_name(&world, "C1").expect("op entity");
        let op = crate::model::operation_of(&world, &e).expect("op");
        let current = op.stamp.expect("generated stamp").0;
        SKIP_CONTOUR_BORE_PLUNGE_SALT.with(|c| c.set(true));
        let old = current_stamp(&world, &op.tool, &op.src, &op.params, "C1", op.setup.as_deref()).expect("old digest").0;
        SKIP_CONTOUR_BORE_PLUNGE_SALT.with(|c| c.set(false));
        assert_ne!(current, old, "the #8444 salt must change the Contour stamp");

        let path = std::env::temp_dir().join(format!("camcraft-8444-pre-salt-{}.camproj", std::process::id()));
        let _ = std::fs::remove_file(&path);
        crate::project::save(&world, &path).expect("save");
        let text = std::fs::read_to_string(&path).expect("read saved project");
        let from = format!("\"stamp\": {current}");
        assert_eq!(text.matches(&from).count(), 1, "one stamp on C1");
        std::fs::write(&path, text.replace(&from, &format!("\"stamp\": {old}"))).expect("rewrite stamp");

        let back = crate::world::new_world();
        crate::project::load(&back, &path).expect("load pre-#8444 project");
        let _ = std::fs::remove_file(&path);
        let e = crate::model::find_by_name(&back, "C1").expect("reloaded op");
        assert_eq!(status_of(&back, &e), OpStatus::Stale, "saved pre-#8444 Contour cache must read Stale");
        let err = crate::posting::post_setup_unwritten(&back).map(|_| ()).expect_err("stale Contour cache must refuse to post");
        assert!(err.contains("C1: inputs moved since generation"), "{err}");

        History::default().execute(&back, GenerateOperation::new(&back, "C1").expect("regenerate"));
        assert_eq!(status_of(&back, &e), OpStatus::Ok);
        crate::posting::post_setup_unwritten(&back).expect("regenerated Contour posts");
    }

    #[test]
    fn the_stamp_writes_the_salt() {
        let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/operation/stamp.rs")).expect("stamp.rs");
        assert!(src.contains("stamp_8444::write(params, &mut h)"), "stamp_full must call the #8444 salt");
    }
}
