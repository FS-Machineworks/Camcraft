## #8835 - 2D Contour: a Helix transition into a new column goes down one stepdown at a time

**What was decided.** Two changes on the bore side of a 2D Contour, where the
level transition is Helix and the first entry is not:

1. The helix starts at the top of the material, because no level opened its
   column. Each of its turns now drops at most one stepdown, also where the
   stated pitch is larger. A smaller stated pitch is kept.
2. Beside a "Do not touch" item, the first orbit of the transition is stepped
   down by `step_to_orbit`, as a moved orbit of a Helix entry is since #8529.
   So the link from the orbit to the lead-in is also cut one stepdown at a time.

**Why.** With no stated pitch, a helix drops up to two radii in one turn. From
the top of the material to the second level this was one turn of two
stepdowns: 8.0 mm with a 4 mm stepdown. The issue reports it beside a "Do not
touch" item. The measurement shows that the item is not the cause: the same
contour with no item cuts up to 8.0 mm too. The item adds the second fault:
the link at depth crosses the core that no level cut.

**Dropped.** A refusal of the transition: the part can be cut safely. A limit
on each helix: a helix into an opened column drops one stepdown (and the
plunge height in air), so its cut is one stepdown with any pitch. A flat turn
at the end of the helix: that is #8658.

**Not changed here.** With a plunge height over 0 and an item that moves the
orbit, the helix after an extra pass can cut under the sloped floor of that
pass (4.80 mm at 1 mm, 5.71 mm at 3 mm). It is #8658, and PR #8807 has its fix
for each such pass.

**Saved projects.** The scoped salt `stamp_8835` takes a bore-side 2D Contour
with a Helix transition under a Ramp, Plunge or Arc entry. Its cache reads
Stale once. Each other operation keeps its stamp.

**Cost to change later.** Low: `pitch_of` in `contour_bore.rs` and one
condition in `contour_avoid_emit.rs`.
