# docs/decisions - one file per PR, gathered into RECOMMENDED.md at the cut

## #8212 - a same-setup prior keeps no cut records

**What was decided.** A rest mask whose stock never crosses a setup keeps
no cut records in its history: `Dexel::drop_cut_records` turns the
history's `record` flag off and clears its cuts, and the three places that
build a same-setup prior (the stock-chain seed in
`crates/app/src/stock_state/stage.rs`, the batch arm of
`crates/app/src/rest.rs` `prior_plan`, and the batch arm of
`crates/app/src/rest/staged.rs` `stage`) mark the held column grid before
it is simulated. `History::add_ops` still runs every refusal - the
non-finite tool span, the tool-kind check and the per-move finiteness
check - on every operation; only the storing of a cut stops. A stock that
crosses a setup (`first_carried`, `Held::Carried`) keeps every record:
its records are the side-on carry receipts of #1805 and readers exist for
them. The verdict walk keeps recording every cut, as before.

**Why.** The peak memory of a late generate grew about 1 KB per cutting
move before it: the cut records of the priors, measured at 187 MiB of a
477 MiB peak on main. A same-setup prior stays a plain column grid - the
tiles already carry the result of each cut. The prototype that dropped
them halved the growth (477 to 289 MiB) with identical program hashes in
all seven rows. Memory is now bounded by the stock grid, not by the move
count.

**What the review of #8703 corrected.** The first version of this file
claimed that no reader can exist for a dropped prior's receipts. One
exists: a lying round bar has a finite floor in its history (#8363), so
`carried_top_in_disk` read the bar without its cuts and refused a drilled
hole to the thread mill (the stock read too high, never too low; no
gouge, but a job that generates on main stopped). The first correction:
the `record` flag guards `carried_top_in_disk`, `exact_turned`,
`history_through`, `exact_lattice`, `material_spans_at` and
`continuous_spans_at`, so a history without records answers no exact
read - it acts as no history, and the reader falls back to the column
tops. `drop_cut_records` also clears `active`, so the active-filtered
readers stay on the column path as well.

The second review of #8703 corrected the fallback itself for a lying
bar. At a through hole the column tops are the drill cone's heights in
the air below the bar's underside, so the plain column-top fallback read
phantom stock and refused a thread mill that generates on main (the
deciding row, comment issuecomment-8040827403, head 114f5953e4). The
rule now: a record-free prior of a laid bar reads its columns against
the bar's own analytic floor - a column whose top is not above the floor
is air, so an open hole stays open (`record_free_top_in_disk` in
`crates/sim/src/stock_sim/laid_cylinder.rs`, reached from
`prior_material_top`). Every other grid still falls back to the plain
column tops. The pins are a lying bar
(`a_thread_mill_in_a_tap_drilled_lying_bar_generates` and
`a_shallow_drill_in_a_lying_bar_is_still_refused` in
`crates/app/tests/thread_entry.rs`) and the sim-level
`prior_material_top_reads_a_record_free_laid_bar_through_hole_as_air`
in `crates/sim/src/verify/prior_tests.rs`: every other fixture of this
PR is a box, and a box's history never has finite bounds, so its exact
reads returned `None` before the guard ever mattered.

**What was considered and dropped.**
- Dropping the records of the verdict walk too: dropped - the walk's
  records are read by the carry verdict, and the issue scoped the fix to
  the priors.
- Sharing one path between the chain and batch prior readings: dropped -
  out of scope; this decision changes where the records are dropped, not
  the reading paths.
- Marking the measured operation's own live stock: dropped - a later
  turned setup reads the records of the stock it cuts.

**What it would cost to change later.** The flag and the marking sites
are small and local; reverting means removing the three
`drop_cut_records` calls. Keeping the records for a new reader would
need that reader to be built on a grid whose history was never marked,
which only the crossing-setup and live-stock paths give today.