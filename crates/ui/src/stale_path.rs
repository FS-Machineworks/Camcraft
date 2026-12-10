//! The operations whose cached path is not current, kept between frames
//! (#6441). The heights key asks each painted frame whether a shown path
//! is stale; the answer needs an operation stamp per operation, so the
//! set is built again only when the document changes (`doc_version`, which
//! every command and every landed generation bumps) and the viewport's own
//! view state (which path is shown) is read live by the caller.
//!
//! Provenance: our own per-frame cache; no external code or vendor material.

use std::sync::{Mutex, MutexGuard, PoisonError};

use camcraft_app::model;
use camcraft_app::operation::{OpStatus, status_of};
use flecs_ecs::prelude::Entity;

use crate::state::State;

#[derive(Default)]
struct Inner {
    doc: Option<u64>,
    ops: Vec<(String, Entity)>,
    builds: u64,
}

/// Interior-mutable stale set held on `FrameCache`.
#[derive(Default)]
pub(crate) struct StaleCache {
    inner: Mutex<Inner>,
}

fn lock(c: &StaleCache) -> MutexGuard<'_, Inner> {
    c.inner.lock().unwrap_or_else(PoisonError::into_inner)
}

impl StaleCache {
    /// Is any stale operation (or a failed one that keeps an earlier path)
    /// shown, as `shown` judges it? The set is rebuilt when the document
    /// changed; a rebuild drops operations that are gone.
    pub(crate) fn any_shown(&self, state: &State, shown: impl Fn(&str, &Entity) -> bool) -> bool {
        let mut inner = lock(self);
        if inner.doc != Some(state.doc_version) {
            inner.ops = camcraft_app::setup::operation_order(&state.world)
                .into_iter()
                .filter(|(_, e)| match status_of(&state.world, e) {
                    OpStatus::Stale => true,
                    OpStatus::Failed => model::toolpath_nonempty(&state.world, e),
                    _ => false,
                })
                .collect();
            inner.doc = Some(state.doc_version);
            inner.builds = inner.builds.saturating_add(1);
        }
        inner.ops.iter().any(|(n, e)| shown(n, e))
    }

    /// How many times the set was built (the counter pin).
    #[cfg(test)]
    pub(crate) fn builds(&self) -> u64 {
        lock(self).builds
    }

    /// How many operations the set holds.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        lock(self).ops.len()
    }
}
