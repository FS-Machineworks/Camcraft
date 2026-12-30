## #10189 - A tap excuses the wall of the hole that it threads, and no other wall

**Decided.** After the core reading of a tap (`tap_core::acquit`), the solid
law runs one more time with the full tap. It reads only the facets that stand
nearer to the axis than the wall of the tapped hole
(`verify::inside_the_tapped_wall`). A gouge there stays, and it holds the post.

- The wall of the hole is read from the model. It is the wall on the declared
  radius. If no wall stands there, it is the widest wall between the entry and
  the floor of the hole that the thread can meet (not wider than the declared
  radius or the major radius of the tap). A round wall goes before a facet with
  corners at different radii (a cross bore). If the model has no such wall, it
  is the declared radius.
- A steep cone between the own wall and a smaller hole is not the own wall.
- The stamp of each tap in a tapping cycle has a salt. A tap path that was
  saved before this change reads Stale one time. It cannot post before it is
  generated again.
- The tolerance is 0.01 mm. A round wall is compared by its vertices, so the
  count of its sides does not matter. A flat is compared by its nearest point.
- The rule reads a smaller hole over the tapped hole in the same way.
- The generation and the check of kept parts at the post use the same function.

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
- *Refuse each wall below the floor of the record.* A record can be shorter
  than its wall. A lower hole of the same size would then be refused too.
- *Use `ThreadBore` of the thread mill.* Its band for a wall is 0.1 mm, and the
  two holes of the third job of the issue are 0.05 mm apart in radius.
- *Change the stock simulation.* It sweeps the tap at its core and still
  reports no gouge for these jobs. The verdict of the operation holds the post.

**Copies and tilt.** The check runs on the path of copy 1. A smaller lower hole
at a different copy of a pattern folder is held by the check of the copies
(#9434), with the full diameter of the tap. A Drill operation takes no tilt, so
there is no 3+2 case.

**Limit.** A lower hole of the same size or wider on the same axis is not
refused: the record does not say if the user wants the thread there.

Two right jobs are refused, both only with a record at the nominal radius. The
refusal is visible, and a record at the tap-drill radius posts.

- The model draws the thread: the roots are the wall on the declared radius,
  and the crests stand inside it.
- A counterbore is wider than the tap-drill hole and not wider than the thread.

**Cost to change.** One function in `camcraft-sim` and two calls in
`camcraft-app`. No file format changes.
