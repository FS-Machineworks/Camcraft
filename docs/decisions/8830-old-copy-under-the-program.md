## #8830 - The old copy that a setup stands on holds the post

**Decided.** The `copied_stock` clause of the post gate (#8078,
`crates/app/src/setup_stock_copy.rs`) judges two more cases, and one more case
gets a note:

- **The copy that a setup of the program stands on.** A setup that takes what
  the one before it leaves is planned on the block of the setup where that
  carry starts. That block is judged now, also when its setup has no
  operation. There is one line for each old copy. It names the setup with the
  copy, the source setup and the setup of the program that stands on it.
- **Not when a cut brings the real block.** A cut in an earlier setup of the
  same hold starts the simulation on the real block, and the simulation carries
  that block past the copy. The program is then judged on the real block, so
  the copy between holds nothing.
- **The touch of "Probe work offset".** The post is held when the generated
  touch expects the copy above the source stock at the X and Y of the touch, or
  where the source stock has no material. A copy in a different hold is a new
  block (#320), so its height is not compared.
- **A note for a stock that the user stated.** When the touch expects a stated
  stock above the stock that its setup was made from, in the same hold, the
  program gets the warning `probe_on_stated_stock`, which names both heights.
  It holds nothing and changes no height.

**Why.**

- The simulation, the heights and the probe all read the old copy. With no
  cut in the setups before, nothing else in the program knows the block of the
  source setup.
- A copy that is larger than its source is the safe side for a path, and #8078
  permits it. It is not the safe side for a touch that sets the work offset:
  the offset gets the difference as an error, or the touch finds nothing.
- The check reads the expected contact in the generated path, not the size of
  the copy. When an earlier cut starts the program on the real block, the touch
  is at the correct height, and the program posts as before.
- A stated stock can be a different piece, or the same one. The document does
  not say which. The scope comment of the maintainer session on #8830 asks for a
  note and no refusal.
- A carry that the simulation refuses is walked too. The old copy behind it is
  then named beside the other refusal.

**The table.** The 96 chains of the review of #8808 are a test
(`crates/app/tests/setup_stock_copy/chain.rs`): each document expects the height
on the machine, is held, or has the note, with no exception.

**The own old block of a setup that takes an earlier stock** is not judged here.
Since #8808 (#8770) the probe and the simulation read the stock that the setup
takes, and not that block. Tests in `setup_stock_copy.rs` follow the ways out
of the hold and read the touch, also in a setup that is turned about Z.

**Dropped.**

- A check of that own old block. An earlier head of this PR had it, for a `main`
  without #8808. No program can reach it now.
- A refusal of each larger copy under a probe: it holds the correct program
  above.
- A copy that follows its source stock: dropped in #8078 for the same reason, a
  silent change of a stock that the user can have placed.
- A check of a `Probe` operation that the user made: its target is stated by
  the user, not read from the stock.

**Cost to change later.** Low: one file, no file format, no new gate kind and one
new warning kind.
