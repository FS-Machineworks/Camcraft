## #8352 - a turning tool's cutting footprint against the workholding, on every move

**What was decided.** The post gate (`fixture_struck::op_hits`) and
generation now judge the turning tool's cutting footprint on every move
of a turning op against the setup's fixtures. The footprint is the box
that the pick-link law (`turning_pick_steel::tool_bands`) already reads:
the nose box (plus and minus one nose radius about the nose-centre path
point), and a boring bar's head and shank. Steel that turns with the part
is read as its revolved envelope. Steel declared fixed is read where it
stands. The check runs with or without a modelled holder body, because
the body law leaves the insert zone out. Its hits join the upright tool
law's hits and never remove one. A move that leaves the turning plane is
refused by name.

**Why.** The path point of a turning insert is the nose centre. The
upright tool law starts at that point, so jaws that end in the band one
nose radius below it were not seen (0.1 to 0.7 mm into the jaws posted).
Steel that turns with the part was judged only where the model has it,
so a block at another angle about the spindle passed, although it sweeps
through the tool's plane on each turn. Reusing the pick-link law's
footprint and the holder law's revolved reading (`read` and `meets`)
adds no new geometry. These laws are already reviewed and exact for a
straight tip motion.

**Considered and dropped.**
- An exact nose circle (a stack of thin bands) in place of the nose box.
  The box is conservative by at most `r (1 - 1/sqrt 2)` at its corners
  (0.23 mm for a 0.8 mm nose). It gives the issue's expected results,
  and it is the footprint that the pick-link law already uses.
- Reusing the holder law's side reading (`sided_pieces`). It refuses a
  path that runs more than 2.5 mm past centre. The footprint box is
  symmetric about the path point, so the path's own signed meridian is
  read as is (side +1). This adds no new refusal for a facing pass past
  centre.
- Judging a tool that is not turning steel (no lathe profile). That tool
  has no lathe footprint to read, so it stays with the upright tool law.

**Cost to change later.** Low. The law is one function
(`turning_pick_steel::footprint_hits`) with two callers. A finer
footprint (an exact nose circle, the insert's full outline) only changes
`tool_bands`.
