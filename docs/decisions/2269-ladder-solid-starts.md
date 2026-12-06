## #2269 - Planar ladders and the solid-restart rule: pin, do not opt in

**What was decided.** The contour, slot and trace ladders do not opt into
`Motion::with_solid_restart()` (the pocket family's rule from #2265). One
test file, `crates/motion/tests/entry_links/ladder_solid_starts.rs`, shows
for each ladder that a pass start after the first of its level never
plunges into material in silence when a helix or a ramp is asked:

- Slot: one walk a level, so there is no pass link. A seated pre-drilled
  hole splits the walk, and the second pass starts on the column that the
  first pass has just cut (read with `plunge_law::column_cleared`).
- Trace: `TraceParams` has no entry field, so no helix or ramp can be
  asked. The test destructures every field, so a new entry field stops it
  compiling and makes its author answer this issue for the trace.
- Contour: its own ring law (`contour_link::ring_entry`) gives each later
  ring the asked entry. On a tabbed level it dives, and an `entry:` note
  names the stand-in and the tab.

**Why.** The issue's done condition allows either an opt-in or a test that
the solid pass starts do not occur (or are named). No ladder showed a
silent solid restart, so a code change would only move toolpaths and
goldens without a safety gain.

**Dropped.** Opting each ladder in: the contour already has an equivalent
ring law, and the slot and trace have no case for the rule to act on.

**Cost to change later.** Low. If a ladder gains a multi-pass level or an
entry parameter, the matching test fails and the opt-in is one call plus a
golden review.
