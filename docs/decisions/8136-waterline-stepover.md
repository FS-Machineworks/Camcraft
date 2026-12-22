## #8136 - 3D Pocket Waterline holds its stepover to half the tool diameter

**Decided:** Waterline in `Pocket3DParams::validate` permits a stepover up to half the tool diameter, the limit of the 2D Pocket. The refusal gives the stepover, the limit and the strategy. Rotary Offset and Multi-Axis Rough read the same parameters and lay the same rings, so they take the same limit. Zigzag and Auto keep the diameter. A saved operation that is refused now reads Stale one time.

**Why:** A point in the middle of the floor can stand a full stepover from the last ring, so one tool radius is the largest value that leaves no post in each pocket. A larger value is clean in some widths and leaves a post of the full depth in the next.

**Dropped:** A check of the rest for each pocket, with values over the radius permitted where they are clean by luck: the same stepover would then pass or fail with a small change of the model. A new default stepover from the tool: the maintainer decides that. Until then a new Waterline pocket with a 4 mm end mill refuses its default 3 mm and names 2.000 mm.

**Change later:** the limit reads the diameter. The flat of a bull-nose or ball tool is smaller; 2D Pocket has the same open point (#8127).

## #8136 - the Waterline limit reads the tip width on indexable mills

**Decided:** For an indexable cutter with a lead angle below 89 degrees, `Tool.diameter` is the swept maximum at the top of the cut, not the width at the tip. The Waterline stepover limit for such a tool reads the cutting diameter at the tip less two nose radii, halved by the reach law: `(DC - 2r) / 2`. The guard lives in the indexable operation gate (`indexable_gate`, the #6120 choke point that already reads the tool facts when the command is created) and in the #8136 staleness salt, so a saved Waterline op over the tip-width limit reads Stale one time. A 90-degree shoulder mill and a round-insert mill keep the half-diameter limit: their nominal and swept diameters are equal, and the motion layer already holds them.

**Why:** the #8140 blocker law (review at https://github.com/NeoTech/Camcraft/pull/8140#pullrequestreview-6461477224): the built-in 45-degree face mill (DC 50, `Tool.diameter` 60, insert r 0.8) accepts a 28 mm stepover under half the swept diameter (30 mm), while the widest band its tip can clear is (50 - 1.6) / 2 = 24.2 mm; a wider one leaves posts of the full depth between the rings.

**Dropped:** a new `Pocket3DParams` field carrying the tip width: about 130 struct literals across the workspace would change, and the motion layer has no tool to read. The app-layer guard follows the established indexable pattern (lead angle, APMX, entry) and validates when the command is created. The pre-existing generic stepover limit in `validate()` (one diameter) is main's own law and is not touched: this PR adds the Waterline limit.

**Change later:** when `Tool` grows a first-class "width at the tip" reading, the guard and the salt both call it through one helper (`waterline_tip_limit`), and the motion layer can adopt it.
