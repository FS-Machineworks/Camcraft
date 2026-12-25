# The setup probe starts on the block that stands (#8911)

**Decision.** The walk of the setup probe (`rest/standing.rs`) starts on the
block of the setup where the stock was last new, also when that setup has no
operation. `stock_sim::carry::walk` gets the setups that the stock passes before
the first cut (`lead`). After the first cut it asks `stock_sim::route`, as before.

**Which clips count.** In #8770, a clip counted when a cut stood before it. Now it
counts too when the block that stands is not the own block of the setup that the
clip enters (`route::blocks_differ`). An unedited copy counts as well: what
stands does not depend on who set the block.

- With equal blocks and no cut behind the clip nothing changes: no digest, no new
  stamp.
- With no cut on the way the probe is not refused, because the height is known:
  the lower of the two blocks.

**Why the segments and not the whole program.** The whole program has the correct
start too. But a tilted cut or a refused carry before the new block would then hold
a probe that it does not affect.

**Stamp.** A probe behind such an empty setup reads Stale one time, also with equal
blocks when a cut stands in the new block (its height does not change). A height that
was made before this change started on the block of the first cut.

**Dropped.**
- To refuse the probe there: the height is known, and the simulation has it.
- To correct the walk only: two of the four rows of the issue do not reach it.
- To correct the rest of the paths too: a path reads such a setup as uncut, which is
  the safe side (#8770).

**Cost to change later.** Small: one condition and one argument.
