## #5890 - a flat face tangent to fillets is its own pick

**Decided.** In the weld of a mesh (`feature::weld_keys`), a planar face
whose width (2 x area / perimeter) is at least 4 times the median width of
its weld group stands alone: it is a plain `Face`, not part of a `Patch`.
The curved strips that remain are re-split by connection, so each fillet is
its own patch. Equal-strip walls (a tessellated cylinder, a dome) have a
ratio near 1 and keep the one-click patch.

**Why.** The weld joins any facets under 40 degrees, so a flat top with
fillets of three or more chords welded with them and the walls into one
band, and a click on the flat took all of it. A flat is far wider than the
strips around it; the ratio separates the two without a pick mode or a UI
change. A mesh has no B-rep faces to read (#4637 is deferred), so the
size rule is the smallest fix.

**Dropped.** A second click or a modifier that refines a patch to its flat
(UI work in several pick consumers); lowering the 40 degree weld (changes
every wall and chain); an area-only threshold (a long strip beats a small
flat). A hint was not added: the flat now picks directly, and a Face needs
no pick at all (seeded cut Z is the stock top; "model top" is a height
reference, pinned by `face_from_top_height`).

**Cost to change.** The ratio is one constant (`FLAT_WIDTH_RATIO`). Patch
ids of a wall that welded with a flat change once (a saved Patch pick of
such a band reads "re-pick"); no generator output changes.
