## #4629 - Check the exit lead-out and descent stretches at depth against the level

**Decided.** The path-kernel entry stage holds each exit lead-out and each
descent stretch at level depth to the crossing law. Neither may properly cross a
cut made or planned or a stay-down link of the level. The check reuses segment
crossings (`entry::level::crosses` over `entry::level::moves`) rather than
blocking above-level helix or ramp sweeps.

- `EntryPlanner::exit_in_level(last, region, cleared, level)` skips any
  lead-out arc that crosses a level move and tries the other side and smaller
  radii. When no clear arc fits, the tool retracts straight up with fallback
  `LEAD_OUT_CROSSES`. The default implementation lifts any crossing lead-out
  with the same fallback reason.
- `EntryPlanner::entry_in_level(first, region, cleared, e, level)` skips any
  entry candidate whose `descent_at_depth` stretch crosses a level move,
  recording `DESCENT_CROSSES` and trying the next kind. The default
  implementation refuses a crossing descent stretch with `DESCENT_CROSSES`.
- Kept #4300 (`LEAD_CROSSES`, `cleared_of`) separate because #4300 is an
  unmerged P7 enhancement outside this bug fix.

**Why.** The verifier's crossing law checks feeds at shared depth. A helix or
ramp turns above the level until its end on the cut start, so checking its
entire 2D circle or slope refuses legal entries above dense rings. Checking only
feeds at level depth prevents same-depth crossings without rejecting safe helices
or ramps.

**Dropped.**
- Checking the whole 2D helix circle or ramp projection above the level, which
  falsely refuses safe helices next to neighboring cut rings.
- Refusing an exit when every lead-out arc crosses, because a straight-up retract
  is always safe.
- Pulling in #4300's `LEAD_CROSSES` and `cleared_of` changes, which belong to a
  separate enhancement issue.

**Cost to change.** `entry_in_level` and `exit_in_level` have provided defaults on
`EntryPlanner`, so existing stand-in planners continue to compile and are held to
the check automatically.
