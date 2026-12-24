## #8454 - The stamp module list, one module per line

**What was decided.** The 21 numbered `mod stamp_<issue>;` declarations move
out of `crates/app/src/operation/mod.rs` into a new
`crates/app/src/operation/stamp_modules.rs`, one per line, sorted by issue
number. `mod.rs` brings them back with `mod stamp_modules;` and one glob, so
every `super::stamp_<n>::` path stays. The write calls that shared a line in
`stamp.rs` get one line each, in the present order: the order feeds the stamp
hash. The six test modules at the end of `stamp.rs` move to
`stamp_test_modules.rs`; `face_feed_tests` stays, because `stamp_full` calls
it. The shared `#[path] mod` lines of `crates/app/tests/operations.rs` get one
module per line.

**Why.** Ten open PRs conflicted in one shared `mod stamp` line (the
measurement in #8454: 10 of 36 conflicted PRs, many in
`crates/app/src/operation/mod.rs`). One module per line, sorted by number,
puts two new fixes on different lines. Formatting only: no behaviour change,
and the split script asserts that the order of the write calls stays.

**The one code change the move needs.** Each moved `stamp_<n>.rs` keeps its
`write` function visible to the whole `operation` tree: `pub(super) fn write`
became `pub(in crate::operation) fn write` in the 21 moved files. The reason:
`pub(super)` names the parent of the module, and the move changed the parent
from `operation` to `stamp_modules`; `pub(in crate::operation)` is exactly the
scope the function had before the move (the first quick gate proved it: 21
`E0603 function write is private` errors at the call sites in `stamp.rs`, and
no other error). No call site, no signature and no body changed. The 10
untouched `stamp_*.rs` files (declared in `mod.rs` or in `stamp.rs` itself)
keep `pub(super)`; their parents did not move.

**What was considered and dropped.**

- Teaching the split script (`split8454.py`, from worker-1) to accept a
  commented module line: dropped. The script refuses a commented line by
  design ("look at it"). The one comment on `mod stamp_8398;` in `mod.rs`
  repeated the comment of its write-call line in `stamp.rs`, so the copy in
  `mod.rs` was removed and nothing is lost.
- Sorting the write calls in `stamp.rs` by number too: dropped. The order of
  the calls feeds the stamp hash; a new order would move every saved stamp
  and read every saved cache stale.

**What it would cost to change later.** Low. The two list files are plain
module lists. A new fix adds one line to `stamp_modules.rs` and one call line
to `stamp.rs`, and the merge of #8454 waits for the PRs that touch these
lines (#8384, #8494), with a final run of the script on the newest tree.