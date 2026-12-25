//! The scoped salt of #9000. Verify now reads the open stock under a shank
//! or a holder that is wider than the cutter (law (c5)). A cache made before
//! can hold a feed that takes such a band through solid stock with a clean
//! verdict, so it reads Stale once and cannot post. Only an op whose wide
//! band can go under the top of its stock is salted: its lowest level plus
//! the height of that band over the tip is under the top. A tool with an
//! imported body is read from its flutes up, and an op with no known bottom
//! or top is salted. A Drill (its cycle law reads the depth), and each kind
//! that the law does not judge, keep their stamp.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the #8959
//! pattern); no vendor material.

use std::hash::Hasher;

use flecs_ecs::prelude::World;

use super::{OpParams, SrcRef};
use crate::model;
use crate::verify::{Cutter, Mode};

/// The height over the tip where the lowest band wider than the cutter of
/// `tool_name` starts. `None`: no such band, or no such tool.
fn lowest_wide_band(world: &World, tool_name: &str) -> Option<f64> {
    let entity = model::find_by_name(world, tool_name)?;
    let tool = model::tool_of(world, &entity)?;
    if crate::tool_body::body_of(world, &entity).is_some() {
        return Some(tool.flute_len);
    }
    let cutter = Cutter::of(&tool);
    let bands = cutter.shank_bands().into_iter().chain(cutter.holder_bands());
    bands.filter(|b| b.2 > 0.0 && b.1 > cutter.radius).map(|b| b.0).reduce(f64::min)
}

/// Whether this op can hold a feed that #9000 judges again.
fn applies(world: &World, tool_name: &str, setup: Option<&str>, src: &SrcRef, params: &OpParams) -> bool {
    let judged = !matches!(
        params.kind().info().mode,
        Mode::Undercut | Mode::Engrave | Mode::Carve | Mode::Radial | Mode::Rotary | Mode::Revolve
    );
    if !judged || matches!(params, OpParams::Drill { .. }) {
        return false;
    }
    let Some(above) = lowest_wide_band(world, tool_name) else { return false };
    if params.tilt().is_some() {
        return true; // its heights are in a different frame
    }
    let bottom = super::resolve_params(world, setup, Some(src), params).ok().and_then(|h| h.bottom);
    match (bottom, super::stamp_8959::judged_top(world, setup, src)) {
        (Some(bottom), Some(top)) => bottom + above < top,
        _ => true,
    }
}

/// Write the salt into `h` where [`applies`] holds.
pub(in crate::operation) fn write(world: &World, tool_name: &str, setup: Option<&str>, src: &SrcRef, params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if !skip_salt() && applies(world, tool_name, setup, src, params) {
        h.write(b"wide-band-open-stock-9000");
    }
}

#[cfg(test)]
thread_local! {
    /// Test seam: digest as a document saved before the salt did.
    pub(in crate::operation) static SKIP_WIDE_BAND_SALT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn skip_salt() -> bool {
    SKIP_WIDE_BAND_SALT.with(std::cell::Cell::get)
}

#[cfg(not(test))]
const fn skip_salt() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddTool, History, SetStock};
    use crate::operation::{Height, OpType, seed_params};
    use crate::stock::StockShape;

    fn salted(world: &World, tool: &str, p: &OpParams) -> bool {
        let mut h = std::hash::DefaultHasher::new();
        write(world, tool, None, &SrcRef::Stock, p, &mut h);
        h.finish() != std::hash::DefaultHasher::new().finish()
    }

    fn slot(bottom: f64) -> OpParams {
        let mut p = seed_params(OpType::Slot.ordinal());
        if let OpParams::Slot { clearance_z, top_z, bottom_z, .. } = &mut p {
            (*clearance_z, *top_z, *bottom_z) = (Height::fixed(50.0), Height::fixed(30.0), Height::fixed(bottom));
        }
        p
    }

    /// A block 30 high. The wide band of "Wide" starts 12 over the tip.
    #[test]
    fn only_an_op_whose_wide_band_can_enter_the_stock_reads_stale() {
        let world = crate::world::new_world();
        let mut h = History::default();
        let mill = crate::tools::catalog().into_iter().find(|(n, _)| *n == "EM-0600-4FL").map(|(_, t)| t).expect("end mill");
        let mut wide = mill.clone();
        (wide.flute_len, wide.shank_d, wide.shank_len, wide.holder_d, wide.holder_len) = (8.0, 6.0, 4.0, 20.0, 25.0);
        let mut narrow = wide.clone();
        narrow.holder_d = 6.0;
        for (name, tool) in [("Wide", wide), ("Narrow", narrow)] {
            h.execute(&world, AddTool::new(&world, name, tool).expect("tool"));
        }
        assert!(salted(&world, "Wide", &slot(29.0)), "no stock, so no known top: stale");
        let stock = StockShape::Box { dx: 100.0, dy: 40.0, dz: 30.0 };
        h.execute(&world, SetStock::new(&world, stock, Default::default()).expect("stock"));
        assert!(salted(&world, "Wide", &slot(10.0)), "the holder ends at Z22: stale");
        assert!(!salted(&world, "Wide", &slot(18.0)), "the holder ends at the top: kept");
        assert!(!salted(&world, "Narrow", &slot(10.0)), "nothing wider than the cutter: kept");
        assert!(!salted(&world, "None", &slot(10.0)), "no such tool: kept");
        assert!(!salted(&world, "Wide", &seed_params(OpType::Drill.ordinal())), "a Drill: kept");
    }

    #[test]
    fn the_stamp_writes_the_salt() {
        let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/operation/stamp.rs")).expect("stamp.rs");
        assert!(src.contains("stamp_9000::write(world, tool_name, setup, src, params, &mut h)"));
    }
}
