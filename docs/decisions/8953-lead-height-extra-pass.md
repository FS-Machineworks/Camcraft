## #8953 - 2D Contour beside a "Do not touch" item: the lead-in height no longer turns off the extra pass

**What was decided.** The check for standing stock at a new ring start
(#8529) reads the lead-in at the level itself. Only the wall side's Plunge
still reads it at the vertical lead-in height over the level. Before, each
entry on each side read it at that height.

**Why.** Only the wall side's Plunge stops at the lead-in height. Each entry
of the bore side, and the Ramp, the Helix and the Arc of the wall side, goes
down to the level, and the lead-in is cut flat there. With a height of one
stepdown or more, the old check read a plane that the level above had cut,
and the extra pass was not made. On the bore side the Ramp then went down in
rapid 3 mm into stock, and the other entries fed 8 mm deep with a stepdown of
4 mm. The issue names Inside only. The pre-read of PR #8990 asked for the
wall side, and a pin measured it: with an arc lead of 5 mm, a Ramp or a Helix
has the same rapid at 1 of 169 places. It is the same line, so it is fixed
here.

**Dropped.** To make each entry stop at the lead-in height: that is a new
behaviour for each contour, with or without an item. To refuse the operation:
the extra pass cuts the part within the stepdown.

**Saved projects.** A 2D Contour takes a new scoped salt in its stamp
(`stamp_salts.rs`) when it has a "Do not touch" item and a lead-in height
more than 0. Its saved path reads Stale one time and does not post until it
is generated again. This includes Outside with a Plunge, whose path does not
change: the simple rule is the safe one. Each other operation keeps its
stamp.

**Cost to change later.** Low. Two lines in `contour_avoid_start.rs`. A
change of them needs a new salt.
