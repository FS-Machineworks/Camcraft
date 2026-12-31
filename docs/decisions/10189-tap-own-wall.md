## #10189 - A tap excuses the wall of the hole that it threads, and no other wall

**Decided.** After the core reading of a tap (`tap_core::acquit`), the solid
law runs one more time with the full tap. It reads only the facets that stand
nearer to the axis than the wall of the tapped hole
(`verify::inside_the_tapped_wall`). A gouge there stays, and it holds the post.

- The wall of the hole is read from the model as one cylinder
  (`verify::tap_ring`). It is the round wall on the declared radius. If no wall
  stands there, it is the widest round wall between the entry and the floor of
  the hole that the thread can meet (not wider than the declared radius or the
  major radius of the tap). A wall under the end of the tap is not read. If the
  model has no such wall, it is the declared radius, and the sides of a hole
  under the floor that has this radius are of it.
- A second round wall at a different radius is never a part of that cylinder,
  whatever the two meshes are. The facets of one plane are put together first,
  so only a corner between two sides stands on the circle. A point on a chord
  (a split side, the edge of a pocket) is of the wall only on a side of it. A
  side is the wall only at its own height: a coarse side of one hole does not
  excuse the finer mesh of a smaller hole under it.
- The axis of the cylinder is read from its corners, up to 0.05 mm from the
  axis of the record. A record that is rounded to 0.001 inch is 0.018 mm off at
  most, and a plain hole then looked like a smaller hole in itself.
- A cross bore names no wall, and a steep cone between the own wall and a
  smaller hole is not of the own wall, however small its step is.
- The post runs the same function on the same bodies as a generation: the
  source, the kept parts and the neighbour parts, and it judges the source too
  (`tap_core::own_wall_problem`). A body that comes, moves or goes can change
  which wall is the own one, so the verdict of the post is the one that a new
  generation gives.
- The refusal at the post names the two ways round (`tap_core::way_round`).
- The stamp of each tap in a tapping cycle has a salt. A tap path that was
  saved before this change reads Stale one time. It cannot post before it is
  generated again.
- The tolerance is 0.01 mm. A side is compared with the circle by its corners,
  so the count of its sides does not matter. A flat among finer sides is
  compared by its nearest point.
- The rule reads a smaller hole over the tapped hole in the same way.

**Why.** The ring from the core to the major diameter is the thread only in the
hole that is tapped. The core of M8 x 1.25 is 6.647 mm. It fits a lower hole of
6.7 or 7.0 mm, so the core reading dropped a true cut of 0.65 or 0.50 mm for
each side, and the program posted.

**Dropped.**

- *Compare with the declared radius only.* A hole can be declared at the
  nominal size of its thread while the model has the tap-drill size. That job
  is right, and this rule would refuse it.
- *Take the narrowest wall in the span* (the first form of this change). With a
  record at the nominal radius and a floor under the step, the smaller lower
  hole was then the own wall, and the job posted (review 1 of PR #10216).
- *Read the own wall at the post from the source and the one body that is
  judged* (the second form). With the stock as the source, the smaller hole of a
  plate that was added later was then the own wall, and the job posted. A right
  tap through two plates was refused, and a new generation did not help
  (reviews 6569552804 and 6570104904).
- *A fixed band of 0.05 mm for the points of a coarse side* (the second form).
  The band is as wide as a step of 0.05 mm in radius. On a mesh with points on
  its chords the smaller hole was then the own wall.
- *Refuse each wall below the floor of the record.* A record can be shorter
  than its wall. A lower hole of the same size would then be refused too.
- *Use `ThreadBore` of the thread mill.* Its band for a wall is 0.1 mm, and the
  two holes of the third job of the issue are 0.05 mm apart in radius.
- *Change the stock simulation.* It sweeps the tap at its core and still
  reports no gouge for these jobs. The verdict of the operation holds the post.

**Copies and tilt.** The check runs on the path of copy 1. A smaller lower hole
at a different copy of a pattern folder is held by the check of the copies
(#9434), with the full diameter of the tap. A Drill operation has no tilt of its
own. A 3+2 tap runs in a setup that turns the part, and the check reads the part
as it stands in that setup. The two cases have a test.

**Limit.** A lower hole of the same size or wider on the same axis is not
refused: the record does not say if the user wants the thread there.

A hole with draft (each wall is a steep cone) has no cylinder. It is read facet
by facet, at its narrow end, and it is the own wall by the same rule as a
cylinder: a straight smaller hole under it is refused. Two plates whose holes
are more than 0.01 mm off each other's axis are read as a step.

A tap that was refused stays refused until it is generated again, also when the
body that it cut is gone.

Three right jobs are refused, each only with a record at the nominal radius. The
refusal is visible and says the way round: a record at the tap-drill radius
posts. No rule on the shape can tell the second one from a wrong job: 7.6 mm
over 6.8 mm with a record at 8.0 mm is right if the 6.8 mm hole is tapped, and
wrong if the 7.6 mm hole is. Only the record can say it.

- The model draws the thread: the roots are the wall on the declared radius,
  and the crests stand inside it.
- A counterbore is wider than the tap-drill hole and not wider than the thread.
- The tap goes on into a wider hole under its own that is not wider than the
  thread.

**Cost to change.** Two files in `camcraft-sim` and two calls in
`camcraft-app`. No file format changes.
