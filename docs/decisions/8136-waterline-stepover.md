## #8136 - 3D Pocket Waterline holds its stepover to half the tool diameter

**Decided:** Waterline in `Pocket3DParams::validate` permits a stepover up to half the tool diameter, the limit of the 2D Pocket. The refusal gives the stepover, the limit and the strategy. Rotary Offset and Multi-Axis Rough read the same parameters and lay the same rings, so they take the same limit. Zigzag and Auto keep the diameter. A saved operation that is refused now reads Stale one time.

**Why:** A point in the middle of the floor can stand a full stepover from the last ring, so one tool radius is the largest value that leaves no post in each pocket. A larger value is clean in some widths and leaves a post of the full depth in the next.

**Dropped:** A check of the rest for each pocket, with values over the radius permitted where they are clean by luck: the same stepover would then pass or fail with a small change of the model. A new default stepover from the tool: the maintainer decides that. Until then a new Waterline pocket with a 4 mm end mill refuses its default 3 mm and names 2.000 mm.

**Change later:** the limit reads the diameter. The flat of a bull-nose or ball tool is smaller; 2D Pocket has the same open point (#8127).
