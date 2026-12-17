## #6374 - The operations on a replaced thread (slice S6a)

**Decided.**

1. **A thread mill is given the nominal size.** A Thread operation gets its major
   diameter from its hole: the hole radius plus the thread depth. On a tap-drill
   bore that is too large: 8.153 mm for M8x1.25 on 6.8 mm. Detect holes and the
   hole pick now give a Thread operation the basic minor radius (D1 / 2, ISO 724)
   for each hole that stands on a thread callout. The crests move in, never out.
   No gouge or collision check changes. Pin:
   `a_thread_mill_on_a_replaced_thread_takes_the_nominal_size_and_stays_under_the_gouge_law`.
   **Not reached:** the solid law does not yet let that mill through, and the
   post is held ("cuts past the finish surface"). The wall of the bore is not
   the cause: the law accepts it. The causes are the faces that the bore opens
   through. The law has no proof for the exit face of a through hole (#7298; a
   plain 6.8 mm hole of the plate meets it too). And it looks for the rim of the
   bore at the declared radius (3.323 mm), while the bore is at 3.4 mm. The
   result is a refusal, never a path.
2. **The post is held when an operation cuts another thread.** For each tap and
   each thread mill on the axis of a callout, the major diameter (0.02 mm), the
   pitch (0.001 mm), the hand, the thread form and the number of starts must be
   those of the callout. M5x0.8 and No.10-32 are 0.006 mm apart in pitch, so the
   limit separates them. Pins: `a_tool_for_another_thread_is_held_by_name`,
   `a_thread_mill_that_reads_the_bore_as_the_minor_is_held_by_name`.
3. **The thread depth is not judged.** A shorter thread than the model shows is
   the choice of the user.
4. **A hole with no thread operation does not hold the post.** The thread can be
   cut by hand or in another program. The readout of the next slice names it.

**Why.** The callout is the only record of the thread after the replacement. A
tap for another thread would pass every gouge check on a plain bore.

**Dropped.** A wider gouge limit on a callout hole, and a thread mill that reads
the callout at generation: the hole list would then show one size and the path
another.

**Cost to change.** One file and three one-line calls.

**Not changed.** A plain 6.8 mm hole that was never a modeled thread keeps its
reading: a thread mill cuts 8.153 mm there, as before.
