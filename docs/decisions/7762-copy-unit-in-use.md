## #7762 - The target seed copies each unit hash on its own and keeps the units the target holds

**Decided.**

- `copy_unit` in `xtask/src/seed.rs` now recognises a package directory (a
  `build/<package>/` entry of cargo's nested layout: a directory whose
  children are all unit-hash directories, `.seed-` debris ignored) and copies
  **each unit hash on its own**:
  - A hash the target does not hold is copied under a temporary name and
    renamed once: the unit is complete or absent, never half there.
  - A hash both sides hold is replaced by the source copy. The same hash
    means the same inputs, so the content is identical. The replacement
    keeps the times of the copied units consistent; the pin
    `a_seeded_checkout_finds_a_build_script_dependency_fresh` needs it: a
    skipped unit would leave the target's newer time over an older copied
    fingerprint, and cargo would compile the dependents again.
  - A hash only the target holds is **never touched**. Before this change,
    the per-package `remove` deleted the whole package tree of the target
    and destroyed the units this worktree built itself; the gate then failed
    with E0463 "can't find crate" on untouched crates when a shared local
    sccache was in use.
- An empty package directory copies nothing and touches nothing. Entries
  that are not package directories (the legacy single-unit entries of
  `deps/`, `.fingerprint/` and `build/<package>-<hash>/`) keep the former
  whole-entry copy. Children with a `.seed-` prefix are skipped (debris of
  an interrupted copy).
- The local-package filter (`is_local` in `copy_units`) is unchanged: a
  nested package directory is named by the bare package name, so the units
  of a local package are still never copied.
- Pinned by `seed_tests::a_unit_hash_only_the_target_holds_is_kept`: the
  source holds hashes 00 and 11 of one package, the target holds its own 22
  and 00 with older content. After the seed, 22 keeps its own content, 11
  is copied in, and 00 takes the source copy.

**Why.**

- The ORDER for #7762 and the maintainer line on the issue (2026-12-24):
  "`copy_unit` must not delete units that are in use". The units in use are
  the unit hashes only the target holds: they are the build products of this
  worktree, and cargo reads them in the next build. Deleting them forces a
  rebuild, and with a shared sccache the rebuild hits E0463 on untouched
  crates.
- The same-hash replacement stays because an existing pin requires it (see
  above): the seed source carries older mtimes, and a newer unit left in
  place would dirty the copied dependents.

**Dropped.**

- Skip-if-exists for every unit (replace nothing): it breaks
  `a_seeded_checkout_finds_a_build_script_dependency_fresh` — the target's
  newer seedbase units would leave seeddep's older copied fingerprint dirty,
  and the build shows "Compiling seeddep" again, which is what the seed
  exists to prevent.
- Keep the per-package `remove` + rename and add a hash list afterwards:
  the remove is the bug; a tree that was not enumerated first cannot be
  removed safely.
- Rename over an existing hash directory: `rename` onto a non-empty
  directory fails. The tmp + remove + rename pattern of this file stays,
  scoped to one hash.

**Cost to change later.** Low. One function in `xtask/src/seed.rs` and its
pin in `seed_tests.rs`. If cargo changes the nested layout again, the
detection (a directory whose children are all hex-named directories) and
the fallback (the former whole-entry copy) must be revisited.