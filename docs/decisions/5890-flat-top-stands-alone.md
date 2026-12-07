## #5890 - a plain click picks one face, a double-click the tangent faces

**Decided (owner, conforms to SolidCraft).** A plain face click picks the
single face under the cursor: a flat top beside fillets alone, or one
fillet / one cylinder wall as one curved face. A double-click picks the
tangent faces round it - the whole smooth band (flat, fillets, walls) as
one `Patch`, what a plain click took before. Alt keeps only its edge
meaning (the one segment). The Face mode shows a visible line: "Click: one
face - Double-click: tangent faces".

**How.** `feature::weld_keys` sets which faces stand alone: a planar face
whose width (2 x area / perimeter) is at least 4 x the median width of its
weld group is a flat of its own; the curved strips left are re-split by
connection. `face_patches` names those curved faces, `tangent_patches` the
bands; `patches` lists both, so every stored `Patch` id resolves as before.
A pure cylinder wall is both with one id. `WeldedFace` carries `sel` (plain)
and `tangent` (double); `tangent_selection` reads the second.

**Why the ratio.** The weld joins facets under 40 degrees, so geometry sees
a flat beside fillets and a rounded pocket's flat wall beside corner strips
as the same shape. Under the owner's rule both mean "one face per click",
so the one rule serves both; equal-strip walls (ratio near 1) stay one face.

**Dropped.** An Alt modifier (first version of this PR); a toolbar toggle;
lowering the 40 degree weld (changes every wall and chain).

**Behaviour change.** A plain click on a welded wall that held a flat now
takes the flat or one curved face; a saved `Patch` id of a whole band still
resolves (`patches` lists bands). MCP picks by explicit face or patch id, so
no MCP parameter is needed. A Ctrl+double-click adds the band beside the
one face the first click added; the command dedupes the shared faces.

**Cost to change.** The ratio is one constant (`FLAT_WIDTH_RATIO`).
