//! The scoped salt of #8810: a 2D Contour raises its level, pass and
//! bore-side stand-in traverses over carried stock (`carried_hop` in
//! `contour_step`, `contour_ring_link`, `contour_bore`, and
//! `substituted_dive_at`), and skips the straight-chord clearance exit on
//! non-Ramp-entry lower levels (`on_path_only` in `contour_bore`). A cache
//! made before can hold the old low rapid into carried stock or the old
//! stand-in dive path under `OpStatus::Ok`, so it reads `Stale` once and
//! refuses to post until regenerated.
//!
//! Scope, read from the motion code: every 2D Contour (`Side::Inside`,
//! `Side::Outside`, `Side::Auto`, and chain rows) whose `links.level` or
//! `links.pass` is `Link::Retract`, `Link::Clearance`, `Link::KeepDown`, or
//! `Link::Auto` (which resolves to `Clearance` with `stay_down_closed`).
//! Every other operation kind keeps its stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the
//! #8368 / #8444 pattern); no vendor material.

use std::hash::Hasher;

use super::OpParams;
use crate::links::Link;

/// Whether this op is a 2D Contour whose traverses or lower-level Ramp
/// transitions #8810 can change.
pub(super) fn applies(params: &OpParams) -> bool {
    let OpParams::Contour { links, .. } = params else {
        return false;
    };
    let in_scope = |l| matches!(l, Link::Retract | Link::Clearance | Link::KeepDown | Link::Auto);
    in_scope(links.level) || in_scope(links.pass)
}

/// Write the #8810 salt into `h` where [`applies`] holds.
pub(in crate::operation) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if applies(params) && !skip_salt() {
        h.write(b"contour-carried-hop-and-on-path-ramp-8810");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam (#8810): digest as a document saved before the salt did.
    static SKIP_CONTOUR_CARRIED_HOP_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_CONTOUR_CARRIED_HOP_SALT.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip_salt() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, CreateOperation, DxfOptions, GenerateOperation, History, ImportDxf, SetStock};
    use crate::links::Links;
    use crate::machining2d::{Lead, Side};
    use crate::machining3d::Entry3D;
    use crate::operation::{ChainOverride, ChainSide, Height, HeightReference, OpStatus, OpType, SrcRef, current_stamp, seed_params, status_of};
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

    fn contour(side: Side, level: Link, pass: Link) -> OpParams {
        let mut links = Links::PLANAR;
        links.level = level;
        links.pass = pass;
        links.transition = Some(Entry3D::Ramp);
        links.approach.plunge_height = 0.5;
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
            entry: Entry3D::Helix,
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

    fn with_row(mut p: OpParams, side: Option<ChainSide>) -> OpParams {
        let OpParams::Contour { chain_overrides, .. } = &mut p else { unreachable!("a 2D Contour") };
        let chain = crate::geometry::sketch_chains::ChainId(1);
        chain_overrides.push(ChainOverride { entity: "sketch".into(), chain, side, reverse: false });
        p
    }

    #[test]
    fn every_contour_link_and_side_reads_stale_and_other_kinds_keep_stamp() {
        let (world, _) = world();
        let bore = SrcRef::Entity("bore".into());
        let stamp = |p: &OpParams, before: bool| {
            SKIP_CONTOUR_CARRIED_HOP_SALT.with(|c| c.set(before));
            let s = current_stamp(&world, TOOL, &bore, p, "C", None).expect("digest");
            SKIP_CONTOUR_CARRIED_HOP_SALT.with(|c| c.set(false));
            s
        };
        for side in [Side::Inside, Side::Outside, Side::Auto] {
            for link in [Link::Retract, Link::Clearance, Link::KeepDown, Link::Auto] {
                let p = contour(side, link, link);
                assert!(applies(&p), "{side:?}/{link:?} is in scope");
                assert_ne!(stamp(&p, true), stamp(&p, false), "{side:?}/{link:?} must read stale");
            }
        }
        for row_side in [None, Some(ChainSide::Inside), Some(ChainSide::Outside)] {
            let p = with_row(contour(Side::Outside, Link::Retract, Link::Retract), row_side);
            assert!(applies(&p), "chain row {row_side:?} is in scope");
            assert_ne!(stamp(&p, true), stamp(&p, false), "chain row {row_side:?} must read stale");
        }
        for kind in [OpType::Pocket, OpType::Face, OpType::Bore] {
            let p = seed_params(kind.ordinal());
            assert!(!applies(&p), "{kind:?} is not a 2D Contour");
            assert_eq!(stamp(&p, true), stamp(&p, false), "{kind:?} keeps its stamp");
        }
    }

    #[test]
    fn a_contour_cache_saved_before_8810_loads_stale_and_refuses_to_post() {
        let (world, mut h) = world();
        let params = contour(Side::Inside, Link::Retract, Link::Retract);
        h.execute(&world, CreateOperation::new(&world, "C1", TOOL, SrcRef::Entity("bore".into()), params).expect("create"));
        h.execute(&world, GenerateOperation::new(&world, "C1").expect("generate"));

        let e = crate::model::find_by_name(&world, "C1").expect("op entity");
        let op = crate::model::operation_of(&world, &e).expect("op");
        let current = op.stamp.expect("generated stamp").0;
        SKIP_CONTOUR_CARRIED_HOP_SALT.with(|c| c.set(true));
        let old = current_stamp(&world, &op.tool, &op.src, &op.params, "C1", op.setup.as_deref()).expect("old digest").0;
        SKIP_CONTOUR_CARRIED_HOP_SALT.with(|c| c.set(false));
        assert_ne!(current, old, "the #8810 salt must change the Contour stamp");

        let path = std::env::temp_dir().join(format!("camcraft-8810-pre-salt-{}.camproj", std::process::id()));
        let _ = std::fs::remove_file(&path);
        crate::project::save(&world, &path).expect("save");
        let text = std::fs::read_to_string(&path).expect("read saved project");
        let from = format!("\"stamp\": {current}");
        assert_eq!(text.matches(&from).count(), 1, "one stamp on C1");
        std::fs::write(&path, text.replace(&from, &format!("\"stamp\": {old}"))).expect("rewrite stamp");

        let back = crate::world::new_world();
        crate::project::load(&back, &path).expect("load pre-#8810 project");
        let _ = std::fs::remove_file(&path);
        let e = crate::model::find_by_name(&back, "C1").expect("reloaded op");
        assert_eq!(status_of(&back, &e), OpStatus::Stale, "saved pre-#8810 cache must read Stale");
        let err = crate::posting::post_setup_unwritten(&back).map(|_| ()).expect_err("stale Contour cache must refuse to post");
        assert!(err.contains("C1: inputs moved since generation"), "{err}");

        History::default().execute(&back, GenerateOperation::new(&back, "C1").expect("regenerate"));
        assert_eq!(status_of(&back, &e), OpStatus::Ok);
        crate::posting::post_setup_unwritten(&back).expect("regenerated Contour posts");
    }

    #[test]
    fn the_stamp_writes_the_salt() {
        let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/operation/stamp.rs")).expect("stamp.rs");
        assert!(src.contains("stamp_8810::write(params, &mut h)"), "stamp_full must call the #8810 salt");
    }
}
