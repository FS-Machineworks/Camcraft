//! The scoped salt of #8105: the clip of a 3D Finish keeps the arcs that
//! cross the outline of its area, where it cut them into chords inside the
//! arc. The path moves on unchanged inputs, so a cache of a clipped 3D
//! Finish reads Stale once: one with area controls or 'Do not touch'
//! ([`write_area`], called only where the controls are not the default),
//! and one on picked faces ([`write_picks`]). A 3D Finish of a whole model
//! is not clipped and keeps its stamp, as does every other kind.
//! Provenance: our own staleness design (`stamp`, the #3704 law, the #7498
//! pattern); no vendor material.

use std::hash::{DefaultHasher, Hasher};

use super::{OpParams, SrcRef};

const SALT: &[u8] = b"finish3d-clip-keeps-arcs-8105";

/// The salt of a 3D Finish with area controls.
pub(super) fn write_area(params: &OpParams, h: &mut DefaultHasher) {
    if matches!(params, OpParams::Finish3D { .. }) {
        h.write(SALT);
    }
}

/// The salt of a 3D Finish on picked faces.
pub(super) fn write_picks(src: &SrcRef, params: &OpParams, h: &mut DefaultHasher) {
    if matches!(src, SrcRef::Selection(_)) {
        write_area(params, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::{OpType, seed_params};

    #[test]
    fn only_a_clipped_3d_finish_takes_the_8105_salt() {
        let salted = |f: &dyn Fn(&mut DefaultHasher)| {
            let mut h = DefaultHasher::new();
            f(&mut h);
            h.finish() != DefaultHasher::new().finish()
        };
        let (finish, pocket) = (seed_params(OpType::Finish3D.ordinal()), seed_params(OpType::Pocket3D.ordinal()));
        let (picks, model) = (SrcRef::Selection(Vec::new()), SrcRef::Entity("part".into()));
        assert!(salted(&|h| write_area(&finish, h)) && salted(&|h| write_picks(&picks, &finish, h)));
        assert!(!salted(&|h| write_picks(&model, &finish, h)), "a whole model is not clipped");
        assert!(!salted(&|h| write_area(&pocket, h)) && !salted(&|h| write_picks(&picks, &pocket, h)));
    }
}
