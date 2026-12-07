//! The kept answers of the model bounds in a setup's frame (#5933). The
//! operation status resolves its Top/Bottom of Model heights through
//! them several times a frame, and each walk read every triangle of every
//! model. An answer is kept for its exact inputs: each kept body's facet
//! allocation (a `Weak`, compared by pointer: a replaced or released mesh
//! never hits, and the `Weak` keeps the allocation from being written in
//! place), its length and the bits of the pose it is bounded under, in
//! model order. Equal inputs give the same bits, so a kept answer is the
//! answer: the stamp, the heights and the stock fit read the same value.
//! One answer per kind, on the thread that asked.
//! Provenance: our own memo over our own setup frame code.

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use crate::geometry::{Aabb, Triangle};
use crate::schema::Location;

/// Which models a bounds answer covers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kept {
    /// Every model but the fixtures.
    Parts,
    /// Every model.
    Every,
}

/// The inputs of one answer: per body, the facets, their length and
/// the pose bits.
pub(super) type Key = Vec<(Weak<[Triangle]>, usize, [u64; 7])>;

struct Entry {
    kept: Kept,
    key: Key,
    aabb: Option<Aabb>,
}

thread_local! {
    static MEMO: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
    static WALKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn pose_bits(loc: &Location) -> [u64; 7] {
    let [a, b, c, d] = loc.rot.map(f64::to_bits);
    [loc.pos.x.to_bits(), loc.pos.y.to_bits(), loc.pos.z.to_bits(), a, b, c, d]
}

/// The key of the bodies, in order.
pub(super) fn key<'a>(bodies: impl Iterator<Item = (&'a Arc<[Triangle]>, &'a Location)>) -> Key {
    bodies.map(|(tris, loc)| (Arc::downgrade(tris), tris.len(), pose_bits(loc))).collect()
}

fn same(a: &Key, b: &Key) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((w, n, p), (v, m, q))| w.strong_count() > 0 && Weak::ptr_eq(w, v) && n == m && p == q)
}

/// The kept answer for `kept` and `key`, or `walk`'s, kept.
pub(super) fn cached(kept: Kept, key: Key, walk: impl FnOnce() -> Option<Aabb>) -> Option<Aabb> {
    let hit = MEMO.with(|m| m.borrow().iter().find(|e| e.kept == kept && same(&e.key, &key)).map(|e| e.aabb));
    if let Some(aabb) = hit {
        return aabb;
    }
    let aabb = walk();
    WALKS.with(|w| w.set(w.get().saturating_add(1)));
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|e| e.kept != kept);
        m.push(Entry { kept, key, aabb });
    });
    aabb
}

/// How many bounds walks ran on this thread (the counter pin).
#[cfg(test)]
pub(super) fn walks() -> u64 {
    WALKS.with(std::cell::Cell::get)
}
