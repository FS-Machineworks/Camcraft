## #5671 - The helix entry of 2D Adaptive holds the lap under the overload cap

**What was decided.** A 2D Adaptive operation with a helix entry and the
default pitch law gets a pitch of at most `OVERLOAD_CAP x optimal_load x
depth of the level` (`machining2d/adaptive_helix_pitch.rs`). The law holds
for the entry and for the helix transitions between levels. A pitch or a
helix angle that the user set stays as it is. A default law that is already
shallower than the cap does not change.

**Cause.** The helix leaves a ramp ring up to one pitch deep. The flat lap
after it removes that ring in one pass. The plan reads the bore as cut to
full depth, so it never sees the lap. On the pocket of the report (140 x 74
mm, tool 12.7 mm, `optimal_load` 0.10, depth 4.03 mm) the lap took 24.0 mm3
for each mm of path. The planner's own cap is 10.2 mm3 for each mm
(`OVERLOAD_CAP` 2.0 x 0.10 x 12.7 mm x 4.03 mm).

**Why this pitch.** The chip section of the lap is about the pitch times the
area that the cutter reaches, divided by the length of the lap. It grows in
a straight line with the pitch. The cap law sets the pitch so that the
section stays inside the cap that the planner allows for its own rings. The
default pitch of the entry law (one turn for each helix diameter) is not a
load law.

**Measured.** The pin `helix_entry_lap` reads the lap on a height map of
the entry (0.2 mm cells), the helix and the lap only. It fails on the
unchanged `main` at 24.0 mm3 for each mm and passes with the cap law, at
loads 0.10 and 0.1464.

**Catalog case.** The case `2d/adaptive-pocket` posts an Adaptive rough
with a helix entry, thus `adaptive-pocket.nc` and `adaptive-pocket.camproj`
are built again from `build.camscript` (`cargo xtask catalog --case
2d/adaptive-pocket`). A script of our own, not the law measures of the test,
swept the flat D6 cylinder along each move of the old and of the new program
(a sample at most each 0.05 mm) against the box model of the case.

| Check | Old | New |
|---|---|---|
| Moves of Adaptive rough | 13205 | 13213 (8 more helix arcs) |
| Wall or floor penetration beyond 0.0015 mm | none | none |
| Rapid into remaining stock | none | none |
| Largest axial depth that one feed move takes | 3.0 mm | 3.0 mm |
| Floor cells that a D6 tool can reach and that stay above Z6 | 0 | 0 |
| Cells where the new program leaves more or removes more stock | - | 0 and 0 |

**Limits.** The angle meter of `law_measure` does not change: it counts a
cell above the cut level at any height, so a lap over a thin ramp ring still
reads a wide contact. The law holds the volume of the lap, not the angle.
The average load of the spiral (the second part of the issue) is not part
of this change. A helix with a set pitch or helix angle is not judged.

**Considered and dropped.** To refuse the helix: a refusal of each helix
entry removes the feature. To plan the lap in the raster: the planner reads
the bore as cut, and a change there moves each adaptive path.
