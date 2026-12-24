## #7515 - Bound `Rest::island_cache` with a FIFO edge budget

**Decided:** Extract `Rest::island_cache` into `crates/sim/src/verify/island_cache.rs` (`IslandCache`) with a FIFO edge budget of `DEFAULT_MAX_EDGES = 2_000_000` live edges across cached planes (keeping `slab_cache` and `None` failed-slice tombstones permanently).

**Why:** The Y-bucket `SliceIndex` (~6.7 bytes/edge) already replaced the 133-byte/edge Y-slab index in `#7539`/`#7678`. The remaining open gap on `#7515` was that `Rest::island_cache` still retained every cut plane's `Region` and `SliceIndex` until `Rest` dropped, so dense reliefs with tens of thousands of planes grew unboundedly. Capping live cached edges at 2M keeps ordinary jobs at 100% cache hit rate (zero extra slicing) while hard-capping `island_cache` live memory on very large reliefs (~45 MB) with bit-for-bit identical findings.

**Dropped:**
- Evicting `None` failed-slice tombstones: they use negligible memory and must stay fail-closed once.
- Removing `island_cache` completely: law (d) re-reads cached planes millions of times.

**Cost / Change later:** One constant (`DEFAULT_MAX_EDGES`) in `crates/sim/src/verify/island_cache.rs`. `rest.rs` stayed under 400 lines (396 lines).
