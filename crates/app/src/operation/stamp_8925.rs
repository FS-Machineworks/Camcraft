//! The scoped salt of #8925: a 2D Contour with a vertical lead-in height left
//! a ridge under a lead-in, and where the ring order changed between two
//! depth bands, a later flat lead-in cut the ridge and a full stepdown. A
//! cache made before reads Stale once; a contour without the height keeps its
//! stamp. The bands come from the whole plan, so the parameters cannot say
//! which contour has two.
//! Provenance: our own staleness design (`stamp`, the #3704 law); no vendor
//! material.

use std::hash::Hasher;

use super::OpParams;

/// Write the #8925 salt into `h` for a 2D Contour with a lead-in height.
pub(in crate::operation) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if matches!(params, OpParams::Contour { links, .. } if links.approach.lead_height > 0.0) {
        h.write(b"contour-band-order-ridge-8925");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::{OpType, seed_params};

    #[test]
    fn only_a_contour_with_a_lead_height_takes_the_8925_salt() {
        let salted = |p: &OpParams| {
            let mut h = std::hash::DefaultHasher::new();
            write(p, &mut h);
            h.finish() != std::hash::DefaultHasher::new().finish()
        };
        let mut p = seed_params(OpType::Contour.ordinal());
        assert!(!salted(&p), "no height keeps its stamp");
        if let OpParams::Contour { links, .. } = &mut p {
            links.approach.lead_height = 2.0;
        }
        assert!(salted(&p), "an old path with the ridge reads stale");
        assert!(!salted(&seed_params(OpType::Pocket.ordinal())), "another kind keeps its stamp");
    }

    #[test]
    fn the_stamp_writes_the_8925_salt() {
        let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/operation/stamp.rs")).expect("stamp.rs");
        assert!(src.contains("stamp_8925::write(params, &mut h)"), "stamp_full must call the scoped salt");
    }
}
