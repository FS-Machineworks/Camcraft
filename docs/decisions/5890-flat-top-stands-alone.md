## #5890 - Alt+click takes the one flat face under the cursor

**Decided.** A plain face click keeps its welded one-click wall: the weld
joins facets under 40 degrees, so a flat top, its fillets and its walls are
one `Patch` (the same rule gives the rounded pocket its one-click wall,
#1808). The Alt pick (`EdgeUnit::Segment`, already "the one segment under
the cursor" for edges) now also takes the one planar face under the cursor
for a face click: `selection_of` returns `FeatureSel::Face(<exact id>)`. The
"Click selects" hint says so. A Face operation needs no pick at all: the
seeded Face stands on the stock top, and "model top" is a height reference
(pinned by `face_from_top_height`).

**Why.** A first try made a wide flat leave its weld by a width ratio. It
split the rounded pocket's one-click wall (`sinker_electrode_body`, #1808)
too: a tangent flat beside corner strips is the same shape in a pocket wall
and in a filleted top, so geometry cannot tell which the user means. The
modifier lets the user say it, with no change to a saved pick, a weld id or
any generator output.

**Dropped.** A width-ratio weld split (breaks #1808's one-click wall);
lowering the 40 degree weld (changes every wall and chain); a viewport-bar
toggle (new state and layout for what one modifier does).

**Cost to change.** A later toggle can map to the same `EdgeUnit::Segment`
branch in `selection_of`.
