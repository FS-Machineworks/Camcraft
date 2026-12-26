//! The scoped salt of #9142: the default break-through of a Thread with
//! more than 4 starts is longer now. A cache made before stops above the
//! exit of its through hole, with no note, so it reads Stale once.
//!
//! Scope: an internal Thread with more than 4 starts, in a through hole,
//! with no stated break-through and no stated bottom. Each other Thread has
//! the moves that it had.
//! Provenance: our own staleness design (`stamp`, the #3704 law); no vendor
//! material.

use std::hash::Hasher;

use super::OpParams;

/// Does the default run of this operation differ from one pitch?
fn applies(params: &OpParams) -> bool {
    matches!(params, OpParams::Thread { external: false, break_through: None, bottom_z: None, passes, holes, .. }
        if crate::machining2d::thread_exit_run(1.0, passes.starts) > 1.0 && holes.iter().any(|h| h.through))
}

/// Write the #9142 salt into `h` for a Thread that runs deeper now.
pub(in crate::operation) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if applies(params) {
        h.write(b"camcraft-thread-exit-run-9142");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drilling::Hole;
    use crate::operation::{Height, OpType, seed_params};

    /// A Thread of `starts` starts in one through hole.
    fn thread(starts: u8) -> OpParams {
        let mut p = seed_params(OpType::Thread.ordinal());
        if let OpParams::Thread { holes, passes, .. } = &mut p {
            passes.starts = starts;
            holes.push(Hole { xy: crate::geo2d::Point2::new(0.0, 0.0), radius: 3.4, entry_z: 5.0, floor_z: 0.0, through: true, stepped: false });
        }
        p
    }

    /// The digest of the salt alone.
    fn salted(p: &OpParams) -> bool {
        let (mut with, none) = (std::hash::DefaultHasher::new(), std::hash::DefaultHasher::new());
        write(p, &mut with);
        with.finish() != none.finish()
    }

    #[test]
    fn only_a_default_through_thread_of_more_than_four_starts_is_salted() {
        assert!(!salted(&thread(1)) && !salted(&thread(4)), "the run is one pitch, as before");
        assert!(salted(&thread(5)) && salted(&thread(8)));
        let edits: [fn(&mut OpParams); 4] = [
            |p| if let OpParams::Thread { break_through, .. } = p { *break_through = Some(1.0) },
            |p| if let OpParams::Thread { bottom_z, .. } = p { *bottom_z = Some(Height::fixed(1.0)) },
            |p| if let OpParams::Thread { external, .. } = p { *external = true },
            |p| if let OpParams::Thread { holes, .. } = p { holes[0].through = false },
        ];
        for (i, edit) in edits.iter().enumerate() {
            let mut p = thread(8);
            edit(&mut p);
            assert!(!salted(&p), "edit {i}: its moves are the same");
        }
    }
}
