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
tiles already carry the result of each cut, and no reader can exist for
its receipts (the issue's own measurement). The prototype that dropped
them halved the growth (477 to 289 MiB) with identical program hashes in
all seven rows. Memory is now bounded by the stock grid, not by the move
count.

**What was considered and dropped.**
- Dropping the records of the verdict walk too: dropped - the walk's
  records are read by the carry verdict, and the issue scoped the fix to
  the priors.
- Sharing one path between the chain and batch prior readings: dropped -
  out of scope; the batch reading keeps its records as the comparison
  reading.
- Marking the measured operation's own live stock: dropped - a later
  turned setup reads the records of the stock it cuts.

**What it would cost to change later.** The flag and the marking sites
are small and local; reverting means removing the three
`drop_cut_records` calls. Keeping the records for a new reader would
need that reader to be built on a grid whose history was never marked,
which only the crossing-setup and live-stock paths give today.