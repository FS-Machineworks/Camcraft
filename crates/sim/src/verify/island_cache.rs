//! Bounded edge-budget cache for per-plane `IndexedSlice` entries (#7515).
//!
//! Keeps total live edges across cached planes under `max_edges` using FIFO
//! eviction (while never evicting `None` failed-slice entries so fail-closed
//! stays instant and exact). Provenance: our own bounded cache over `Rest`.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use super::IndexedSlice;
use crate::geo2d::Region;

/// Default edge budget across all cached plane slices (~45 MB peak for
/// `Region` + Y-bucket `SliceIndex` combined, instead of unbounded width^4
/// growth on dense reliefs).
pub(super) const DEFAULT_MAX_EDGES: usize = 2_000_000;

/// Total number of polygon edges in `region`.
pub(super) fn region_edges(region: &Region) -> usize {
    region.loops().iter().map(|l| l.points().len()).sum()
}

pub(super) struct IslandCache {
    map: RefCell<HashMap<u64, Option<Rc<IndexedSlice>>>>,
    order: RefCell<VecDeque<(u64, usize)>>,
    edges: Cell<usize>,
    max_edges: usize,
    #[cfg(test)]
    evictions: Cell<usize>,
}

impl IslandCache {
    pub(super) fn new() -> Self {
        Self::with_budget(DEFAULT_MAX_EDGES)
    }

    pub(super) fn with_budget(max_edges: usize) -> Self {
        Self {
            map: RefCell::new(HashMap::new()),
            order: RefCell::new(VecDeque::new()),
            edges: Cell::new(0),
            max_edges,
            #[cfg(test)]
            evictions: Cell::new(0),
        }
    }

    #[cfg(test)]
    pub(super) fn evictions(&self) -> usize {
        self.evictions.get()
    }

    #[cfg(test)]
    pub(super) fn cached_edges(&self) -> usize {
        self.edges.get()
    }

    pub(super) fn get(&self, key: u64) -> Option<Option<Rc<IndexedSlice>>> {
        self.map.borrow().get(&key).cloned()
    }

    pub(super) fn insert(&self, key: u64, value: Option<Rc<IndexedSlice>>) {
        let mut map = self.map.borrow_mut();
        if map.contains_key(&key) {
            return;
        }
        let Some(ref slice) = value else {
            // Keep failed-slice tombstones forever (negligible memory, fail-closed).
            map.insert(key, None);
            return;
        };
        let cost = region_edges(slice.region());
        if self.max_edges > 0 {
            let mut order = self.order.borrow_mut();
            let mut total = self.edges.get();
            while total.saturating_add(cost) > self.max_edges
                && let Some((old_key, old_cost)) = order.pop_front()
            {
                if map.remove(&old_key).is_some() {
                    total = total.saturating_sub(old_cost);
                    #[cfg(test)]
                    self.evictions.set(self.evictions.get().saturating_add(1));
                }
            }
            order.push_back((key, cost));
            self.edges.set(total.saturating_add(cost));
        }
        map.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo2d::{Loop, Point2};

    fn square(s: f64) -> Region {
        let l = Loop::new(vec![
            Point2::new(0.0, 0.0),
            Point2::new(s, 0.0),
            Point2::new(s, s),
            Point2::new(0.0, s),
        ])
        .expect("square");
        Region::new(vec![l]).expect("region")
    }

    #[test]
    fn fifo_eviction_keeps_edges_within_budget_and_keeps_failed_tombstones() {
        let cache = IslandCache::with_budget(8); // fits 2 squares (4 edges each)
        let s1 = Rc::new(IndexedSlice::new(square(10.0)));
        let s2 = Rc::new(IndexedSlice::new(square(20.0)));
        let s3 = Rc::new(IndexedSlice::new(square(30.0)));
        cache.insert(99, None); // tombstone
        cache.insert(1, Some(s1));
        cache.insert(2, Some(s2));
        assert_eq!(cache.cached_edges(), 8);
        assert_eq!(cache.evictions(), 0);
        cache.insert(3, Some(s3));
        assert_eq!(cache.evictions(), 1);
        assert_eq!(cache.cached_edges(), 8);
        assert!(cache.get(1).is_none(), "oldest live slice evicted");
        assert!(cache.get(2).is_some() && cache.get(3).is_some());
        assert!(matches!(cache.get(99), Some(None)), "failed tombstone kept forever");
    }
}
