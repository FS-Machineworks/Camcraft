## #8830 - The old copy that a setup stands on holds the post

**Decided.** The `copied_stock` clause of the post gate (#8078,
`crates/app/src/setup_stock_copy.rs`) judges two more cases:

- **The copy that a setup of the program stands on.** A setup that takes what
  the one before it leaves is planned on the block of the setup where that
  carry starts. That block is judged now, also when its setup has no
  operation. There is one line for each old copy. It names the setup with the
  copy, the source setup and the setup of the program that stands on it.
- **The touch of "Probe work offset".** The post is held when the generated
  touch expects the stock above the source stock at the X and Y of the touch,
  or where the source stock has no material.

**Why.**

- The simulation, the heights and the probe all read the old copy. With no
  operation in the setups before, nothing else in the program knows the block
  of the source setup.
- A copy that is larger than its source is the safe side for a path, and #8078
  permits it. It is not the safe side for a touch that sets the work offset:
  the offset gets the difference as an error, or the touch finds nothing.
- The check reads the expected contact in the generated path, not the size of
  the copy. When an earlier operation starts the program on the real block, the
  touch is at the correct height, and the program posts as before.
- A carry that the simulation refuses is walked too. The old copy behind it is
  then named beside the other refusal.

**Dropped.**

- A refusal of each larger copy under a probe: it holds the correct program
  above.
- A copy that follows its source stock: dropped in #8078 for the same reason, a
  silent change of a stock that the user can have placed.
- A check of a `Probe` operation that the user made: its target is stated by
  the user, not read from the stock.

**Cost to change later.** Low: one file, no file format and no new gate kind.
