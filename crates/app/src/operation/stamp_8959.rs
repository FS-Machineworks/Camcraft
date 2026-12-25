//! The scoped salt of #8959. A lateral rapid that the program ahead cleared
//! for the cutter is now read for the shank and the holder too, and a 3D
//! Finish hop rides over the stock beside its holder. A cache made before can
//! hold such a rapid with a clean verdict, so it reads Stale once and cannot
//! post. A rapid over the stock top was never in question. So the salt is for an
//! upright op whose clearance plane is under that top, for an upright Drill
//! whose Retract is (its hole-to-hole rapid rides there), and for each upright
//! 3D Finish: its hops ride on the prior stock itself. A tilted op has no
//! stock of the program ahead to be re-read against. Every other operation
//! keeps its stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the #8825
//! pattern); no vendor material.

use std::hash::Hasher;

use flecs_ecs::prelude::World;

use super::{OpParams, SrcRef};

/// Whether this op can hold a rapid that #8959 judges again.
fn applies(world: &World, setup: Option<&str>, src: &SrcRef, params: &OpParams) -> bool {
    if params.tilt().is_some() {
        return false;
    }
    if matches!(params, OpParams::Finish3D { .. }) {
        return true;
    }
    let top = crate::setup_stock::effective_stock_aabb(world, setup).map(|b| b.max.z);
    let hop = |h: super::ResolvedHeights| match h.retract {
        Some(r) if super::clearance_stock::reread_under_plane(params) => h.clearance.min(r),
        _ => h.clearance,
    };
    let plane = super::resolve_params(world, setup, Some(src), params).ok().map(hop);
    top.zip(plane).is_some_and(|(top, plane)| plane < top)
}

/// Write the salt into `h` where [`applies`] holds.
pub(in crate::operation) fn write(world: &World, setup: Option<&str>, src: &SrcRef, params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if !skip_salt() && applies(world, setup, src, params) {
        h.write(b"rapid-stack-over-prior-8959");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved before the salt did.
    static SKIP_RAPID_STACK_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_RAPID_STACK_SALT.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip_salt() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, History, SetStock};
    use crate::operation::{Height, OpType, Tilt, current_stamp, seed_params};
    use crate::schema::Location;
    use crate::stock::StockShape;

    #[test]
    fn only_an_op_whose_rapids_are_read_again_reads_stale() {
        let world = crate::world::new_world();
        let mut h = History::default();
        let stock = StockShape::Box { dx: 80.0, dy: 50.0, dz: 10.0 };
        h.execute(&world, SetStock::new(&world, stock, Location::default()).expect("stock"));
        let mill = crate::tools::catalog().into_iter().find(|(n, _)| *n == "EM-0800-4FL").map(|(_, t)| t).expect("end mill");
        h.execute(&world, AddTool::new(&world, "EM8", mill).expect("tool"));
        let salted = |p: &OpParams| {
            let stamp = |before: bool| {
                SKIP_RAPID_STACK_SALT.with(|c| c.set(before));
                let s = current_stamp(&world, "EM8", &SrcRef::Stock, p, "Op", None).expect("digest");
                SKIP_RAPID_STACK_SALT.with(|c| c.set(false));
                s
            };
            stamp(true) != stamp(false)
        };
        let face = |clearance: f64, lean: Option<Tilt>| {
            let mut p = seed_params(OpType::Face.ordinal());
            if let OpParams::Face { cut_z, clearance_z, tilt, .. } = &mut p {
                (*cut_z, *clearance_z, *tilt) = (Height::fixed(5.0), Height::fixed(clearance), lean);
            }
            p
        };
        let drill = |clearance: f64, hop: Option<f64>| {
            let mut p = seed_params(OpType::Drill.ordinal());
            if let OpParams::Drill { clearance_z, retract_z, top_z, .. } = &mut p {
                (*clearance_z, *retract_z, *top_z) = (Height::fixed(clearance), hop.map(Height::fixed), Height::fixed(5.0));
            }
            p
        };
        assert!(salted(&drill(30.0, Some(8.0))), "a drill that hops in the stock: stale");
        assert!(!salted(&drill(30.0, Some(10.0))), "a drill that hops at the stock top: kept");
        assert!(!salted(&drill(30.0, None)), "a drill that hops at Clearance: kept");
        assert!(salted(&seed_params(OpType::Finish3D.ordinal())), "a 3D Finish: stale");
        assert!(salted(&face(8.0, None)), "a clearance plane in the stock: stale");
        assert!(!salted(&face(10.0, None)), "a clearance plane at the stock top: kept");
        assert!(!salted(&face(30.0, None)), "a clearance plane over the stock: kept");
        let lean = Tilt { basis_version: 1, a_deg: 45.0, b_deg: 0.0, origin: [0.0, 0.0, 5.0] };
        assert!(!salted(&face(8.0, Some(lean))), "tilted: kept");
    }
}
