## #5640 - An include boundary that adds no area is refused; boundaries are judged along the tool axis at the door

**What was decided.**

- An include boundary is a union with the area (step 4 of the area law).
  On a clearing kind (the pocket family), an include that lies wholly
  inside the area that the operation already machines adds nothing. It
  was accepted without effect, and the path ran outside the loop that the
  user meant as a limit. Generation and the preview now refuse it by name
  (`INCLUDE_ADDS_NOTHING`). The refusal names the control that does limit
  the area: the closed Boundary with its Inside side, or an exclude.
- The include stays a union. An include that adds area works as before.
- The closed Boundary (`area.open` with a closed ring) with its Inside
  side now keeps the ring's interior. Before, the law took as Inside the
  side that held more of the operation's area (the open-chain rule). So a
  small ring with Inside kept everything outside it: the pinning test
  showed a path at X -15..75 for a loop at X 10..30. A ring has an
  interior, so the rule for an open chain does not apply to it.
- The Apply door (`area_pick_issue`) refuses an open, include or exclude
  boundary that is seen edge-on along the operation's tool axis. The
  check reads the picks in the tilted plane, so it holds for 3+2 too.
  Before, generation refused it with the "from above" sentence.
- The pick door of a tilted pocket: when the world-Z walk refuses a pick
  as a collapse "from above", the door now gives the generator's own
  refusal of a tilted selection ("a tilted plane cannot yet index a picked
  selection - pick a whole model instead"). It refuses nothing new.

**Why.** The issue's reading shows the include changes nothing in every
frame, upright included: the area of a whole-model pocket already holds
the loop. So the fault is not the tilt. Boundary picks are already read in
the tilted plane (`boundary_ctx`). The fault is an accepted control that
does nothing (Prime Directive: refuse visibly). The closed Boundary
(`area.open` with a ring, side Inside) does limit the path in the tilted
plane. The new pinning tests show this at 0, at `a` 90 and at `a` 30 /
`b` 20.

**Considered and dropped.**

- Make an include clip (intersect) on a whole-model pocket. Dropped: this
  changes the documented law for every kind and every saved project, and
  the closed Boundary already does it.
- Refuse at the edit door. Dropped: the area that the include must add to
  is the generator's region walk. The door does not compute it. The
  refusal is at generation and in the preview (`region_of` draws nothing).
- Refuse every picked selection on a tilted op at the create and edit
  doors. Dropped: create, paste and older projects would refuse where
  generation already refuses by name (`opframe_picks` pins that path).
- The refusal on the Face, contour, finish and ride families. Dropped: the
  issue is about the pocket family. A redundant include on a finish pass
  is pinned as harmless (`setup_align_3d`).

**Cost to change later.** A saved operation with a closed-ring Boundary
and side Inside now cuts inside the ring. Before, it cut outside the
ring, which is wrong output. An operation that has a redundant include on a
pocket-family kind now refuses at generation, and its message says what to
do instead. Lifting the refusal is one condition in `boundary_include.rs`.
