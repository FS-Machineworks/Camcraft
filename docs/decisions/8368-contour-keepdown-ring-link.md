## #8368 - 2D Contour pass link Keep down: never deeper than one stepdown below the levels above

**What was decided.** A keep-down ring-to-ring feed of 2D Contour now has
one more proof (`contour_pass_floor::cut_above`): the stock over the
straight feed is at most one stepdown thick. That holds on the path's
first level (the drop from the entry top is at most one stepdown), or when
the path already fed the same way (same ends in XY, same direction, a
level feed) at a plane at most one stepdown above. Otherwise the link
lifts by the existing hop template, and the link tally names the reason:
"staying down would have fed through stock that the level above did not
cut on that way". The law sits in `contour_link::ring_link`, so it holds
for the region contour and for the avoid/whole-model contour paths that
call the same function.

**Why.** With the Arc transition the first level lifted on the
ring-to-ring way (its proof failed against that level's dive), but the
second level stayed down on the same way: an 8 mm feed with a 4 mm
stepdown (10 mm with stepdown 5), with no note. The proof read the room
and the planned cuts at its own plane only, never the stock above it.

**Considered and dropped.**
- A height model of the stock under the link (the issue probe's grid):
  general, but costs a stock model per link in the generator; the exact
  way match covers the planned case (a contour ring's ends are the same at
  each level) and lifts in every other case, which is always safe.
- Allow the drop below any cut that crosses the way: a partial crossing
  leaves stock at full height beside it.
- Refuse the operation: the lift is a legal, known motion; a refusal would
  stop a job that the retract link finishes.

**Cost to change later.** Local: one function and one call. A later
stock-model proof can replace `cut_above` without changing its callers.
Carried stock above Top Z (an entry top above Top Z) makes the first
level deeper than one stepdown; such a link now lifts on every level
unless a level above fed it, the safe side.
