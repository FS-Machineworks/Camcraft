## #10189 - A tap excuses the wall of the hole that it threads, and no other wall

**Decided.** After the core reading of a tap (`tap_core::acquit`), the solid
law runs one more time with the full tap. It reads only the facets that stand
nearer to the axis than the wall of the tapped hole
(`verify::inside_the_tapped_wall`). A gouge there stays, and it holds the post.

- The wall of the hole is read from the model. It is the wall on the declared
  radius. If no wall stands there, it is the narrowest wall between the entry
  and the floor of the hole. If the model has no wall there, it is the declared
  radius.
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
- *Refuse each wall below the floor of the record.* A record can be shorter
  than its wall. A lower hole of the same size would then be refused too.
- *Use `ThreadBore` of the thread mill.* Its band for a wall is 0.1 mm, and the
  two holes of the third job of the issue are 0.05 mm apart in radius.
- *Change the stock simulation.* It sweeps the tap at its core and still
  reports no gouge for these jobs. The verdict of the operation holds the post.

**Limit.** A lower hole of the same size or wider on the same axis is not
refused: the record does not say if the user wants the thread there.

**Cost to change.** One function in `camcraft-sim` and two calls in
`camcraft-app`. No file format changes.
