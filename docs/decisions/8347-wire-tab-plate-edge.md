## #8347 - a wire tab on a sliver that the kerf and the plate edge cut off holds nothing

**What was decided.** The hold law reads the main cut of a tabbed wire cut
against the closed outline of the WHOLE path (main cut and tab cut-off),
not against the outline of the main cut alone. A piece that the main cut
leaves wholly inside the whole cut's outline is freed by the main cut: it
has no link to the stock outside that outline. The finding is the one that
exists, "the tabs do not hold it", and it refuses the post as before.

**Why.** Before, a piece counted as freed only when it lay inside the main
cut's own filled outline. The tab gap keeps that outline open, so a punch
whose kerf runs off the plate edge on both sides of its tab was "held" by a
sliver of steel that nothing joins to the clamped plate. The whole path's
outline is closed, and the sliver lies inside its kerf band, so the
punch-and-sliver piece is now seen as loose. Pieces that the tab really
joins to the plate reach outside the whole outline and stay held; the fill
of the whole path holds the main cut's fill, so no piece that was freed
before is now held.

**Considered and dropped.** (1) Treat only the largest piece as the clamped
plate: wrong where the punch is most of the plate, or where the kerf splits
the plate frame in two clamped halves. (2) Test whether a piece touches the
stock's outer edge: the sliver touches the edge too, so this does not see
the defect.

**Cost to change later.** One function (`scan` in
`crates/sim/src/verify/wire/slug.rs`); the pins are
`a_tab_on_a_sliver_cut_off_from_the_plate_holds_nothing` (sim) and
`a_tab_whose_kerf_runs_off_the_plate_edge_refuses_the_post` (app).
