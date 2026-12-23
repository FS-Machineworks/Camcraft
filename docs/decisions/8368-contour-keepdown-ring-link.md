## #8368 - 2D Contour pass link Keep down: never deeper than one stepdown below the levels above

**What was decided.** A keep-down ring-to-ring feed of 2D Contour now has
one more proof (`contour_pass_floor::cut_above`): the stock over the
straight feed is at most one stepdown thick. That holds on the path's
first level (the drop from the entry top is at most the stock carried
over Top Z plus one stepdown, as deep as that level's own rings), or when
the path already fed the same way (same ends in XY, same direction, a
level straight feed) at a plane at most one stepdown above.

Where that proof fails, the link lifts by the existing hop template and
dives straight down at the next ring's lead-in `e2`
(`contour_pass_floor::lifted_dive`, the plain `ring_dive` with the #6254
stand-in note for the asked entry). It does not hand the ring to the
asked entry (the arc or the arm) and its substituted dive. The dive is
posted only where `plunge_law::disc_cleared` proves that the path has
cleared the full tool disc at `e2` down to one stepdown above the level,
so the plunge meets at most one stepdown of stock. Where it is not
proved, the operation is refused by name
(`approach::KEEP_DOWN_DIVE_REFUSAL`). The link tally names the lift:
"staying down would have fed through stock that the level above did not
cut on that way". The law sits in `contour_link::ring_link`, so it holds
for the region contour and for the avoid/whole-model contour paths that
call the same function.

**Why.** With the Arc transition the first level lifted on the
ring-to-ring way (its proof failed against that level's dive), but the
second level stayed down on the same way: an 8 mm feed with a 4 mm
stepdown (10 mm with stepdown 5), with no note. The proof read the room
and the planned cuts at its own plane only, never the stock above it.

The first version of this change only lifted and then let the asked entry
engage the ring. A stock simulation showed that this is not enough:
- the arc's fallback dive point (`descent_dive::dive_point`) is picked
  against the certified room, not against the stock this path left, and
  it plunged 20 to 28 mm through a sliver beside the ring that main's
  (too deep) link feed had cleared;
- an Arc transition on a lifted ring descends through a lane that the
  level above did not open (the #8267 defect), up to 5.2 mm on a 4 mm
  stepdown, in stock that main never cut;
- with stock carried above Top Z every link lifted, and the replacement
  entries cut deeper than anything main cut.
Every entry of a ring one level up landed at `e2` (the lead or the ring
starts there), so the disc at `e2` is the column the levels above opened.

**What is proved, and what is not.** A posted keep-down feed meets at most
one stepdown of stock over its way (the first level: the carried stock
plus one stepdown). A lifted link's dive meets at most one stepdown of
stock over the full tool disc at `e2`. Nothing here proves the other
entries of the path: `dive_point` still does not read the stock in
general (a separate defect, see the PR).

**Considered and dropped.**
- A height model of the stock under the link (the issue probe's grid):
  general, but costs a stock model per link in the generator; the exact
  way match covers the planned case (a contour ring's ends are the same at
  each level).
- Allow the drop below any cut that crosses the way: a partial crossing
  leaves stock at full height beside it.
- Lift and let the asked entry engage the ring: see "Why".
- Refuse the operation on every lift: the dive at an opened `e2` is a
  legal, known motion; a refusal would stop a job that it finishes.

**Cost to change later.** Local: two functions and one call. A later
stock-model proof can replace `cut_above` without changing its callers;
once `dive_point` reads the stock, a lifted ring could take the asked
entry again.
