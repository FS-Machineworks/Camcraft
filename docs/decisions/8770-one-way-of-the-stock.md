# One way of the stock through the setups (#8770)

**Decision.** `stock_sim::route` answers which setups the stock passes on its
way into a setup. The program simulation (`stock_sim_carry.rs`) and the rest
(`rest/across.rs`) both ask it. Each went from operation to operation before,
so a setup with no operation was in neither, and #8755 had corrected the rest
only.

Two such setups are read now:

- the setup that an old copy was made from: the stock starts on the real block;
- a setup with no operation and a block that the user gave it, when that block
  is not the one that the program holds.

A block that `CreateSetup` copied and that nobody changed is no word of the
user, so it is not read as a block of its own. In each other case the way is the
one step that it was: paths, stamps and verdicts of such documents stay.

**The probe after a cut in the same hold.** With "Its own stock" in the same
hold the part was not moved, so the cuts before it are in the stock. The rest
reads that setup as uncut on purpose, which is the safe side for a path. It is
the wrong side for a probe that states the work offset. So the setup probe
reads what stands (`rest/standing.rs`), by the walk of the simulation: the exact
face of the block, lowered to what the cuts left. The digest of those cuts is
in its stamp, so such a probe reads Stale one time, and again when a cut before
it changes.

**Dropped.**
- To refuse the probe in such a setup: it is the default of a setup that holds
  the part in the same way, and the real height is known.
- To let the rest cross such a boundary too: it would take away material from
  the paths of all these documents. That is a question of its own.

**Cost to change later.** Small: one function with two callers.
