## #6382 - 2D Chamfer Side Auto takes the Contour's level law on picked rings

**Decided:** On picked model rings, 2D Chamfer resolves Side Auto with the
same level law as 2D Contour (#1933, `contour_auto_pick`). A ring that bounds
air at its own level (a bore) resolves Inside. A ring that bounds material
(an outside edge) resolves Outside. An undecided reading on rings is refused
by name, as for the Contour. The properties page shows the resolved side for
2D Chamfer with the Contour's note.

**Why:** Before, Auto meant Outside on every picked ring. On a bore with a
tip offset the cone axis then stood in the metal, the band was wider than the
programmed width, and the post refused a gouge. With no tip offset the pass
ran conventional instead of climb. One law for both operations keeps the note
and the generated path in agreement.

**Dropped:** A chamfer-only Auto rule (for example, from the ring winding).
It would be a second law that can disagree with the Contour's. A whole-model
or sketch source is not changed: its law was already correct.

**Not done here:** The viewport does not yet draw the resolved side on the
picked edges before Generate. The note on the properties page names it.

**Cost to change:** The match in `contour_auto_pick::chamfer_rings_inside`
and one pattern in `selection.rs`.
