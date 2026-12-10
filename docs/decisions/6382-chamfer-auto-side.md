## #6382 - 2D Chamfer Side Auto takes the Contour's level law on picked rings

**Decided:** On picked model rings, 2D Chamfer resolves Side Auto with the
same level law as 2D Contour (#1933, `contour_auto_pick`). A ring that bounds
air at its own level (a bore) resolves Inside. A ring that bounds material
(an outside edge) resolves Outside. An undecided reading on rings is refused
by name, as for the Contour. The properties page shows the resolved side for
2D Chamfer as a state word only (#6176): "Auto -> Inside", "Auto -> Outside"
or "Auto -> undecided". The reason of a refused side goes to the Issues card
through the generation's refusal. The 2D Contour's note does not change.

For a chamfer, the law reads each picked piece on its own (an outer ring with
its own holes; an outline and a bore in it stay one piece). When the pieces
of one selection resolve to different sides, the generation is refused by
name: "the picked edges need different sides; pick them in separate
operations". The operation row shows the failed state and the Issues card
gives the reason. We chose the refusal, not a cut of each piece on its own
side: `chamfer_picked` offsets and orders the whole region with one `inside`
flag, so a per-piece side would need a second path assembly in the
generator. The refusal is the smaller safe change.

A ring is a hole of its piece by nesting, not by material. An island rim
picked with the outline, but without its pocket rim, is a hole of the outline
piece. So each hole's own disc also reads the law, and it must take the other
side (a bore's disc reads Inside under an Outside piece). A hole that reads
the same side as its piece makes the selection mixed, with the same refusal.
A hole whose disc reads undecided refuses with the law's own sentence.

**Saved jobs:** A saved 2D Chamfer with Side Auto on a picked bore posts
different G-code after Generate (Inside, climb); its old cache reads Stale
once (the scoped salt `chamfer-auto-level-side-6382`, only for Side Auto on a
Selection source). Outside edges do not change. A saved Chamfer Auto on
picked rings that reads Undecided, or whose pieces need different sides, is
now refused by name where it generated before (all rings Outside). Whole-model and
sketch sources keep their stamp (the edge-work catalog example included).

**Why:** Before, Auto meant Outside on every picked ring. On a bore with a
tip offset the cone axis then stood in the metal, the band was wider than the
programmed width, and the post refused a gouge. With no tip offset the pass
ran conventional instead of climb. One law for both operations keeps the note
and the generated path in agreement. One answer for the union of the rings
let an island rim beside a larger bore rim take the bore's side, which cuts
the island from inside its own metal. A per-piece reading alone still let
an island held as a hole of the outline take the outline's side (Outside),
which offsets the island into its own metal.

**Dropped:** A chamfer-only Auto rule (for example, from the ring winding).
It would be a second law that can disagree with the Contour's. A whole-model
or sketch source is not changed: its law was already correct. A cut of each
piece on its own side (see above). A change of the 2D Contour's union
reading: it has the same mixed-ring gap on main and is left for the
follow-up #6428. The Contour's reason sentences on the properties page: they
are on main, and #6428 can change them with the Contour's law. A name of the
refused reason on the Chamfer page: the owner rule #6176 puts every reason on
the Issues card.

**Not done here:** The viewport does not yet draw the resolved side on the
picked edges before Generate. The note on the properties page names it.
Each piece is probed over the Z span of the whole selection. A pocket rim
picked with the outline is a hole whose disc holds the island metal too; when
that metal decides the disc's reading, the selection is refused, not cut. The
state word "Auto -> undecided" also shows for a pick with no ring to read yet.

**Cost to change:** The match in `contour_auto_pick::chamfer_rings_inside`,
the per-piece loop in `contour_auto_pick::auto_side_of_picks`, the hole
check in `contour_auto_pick::piece_side`, the
`per_ring` argument in `selection.rs`, the Chamfer2D pattern of the side note
and `chamfer_side_word` in `params_page.rs`, the Selection arm of 2D Chamfer in `generate.rs` and the
stamp salt `contour_auto_pick::chamfer_stamp_salt`.
