## #8347 - a wire tab on steel that the kerf and the plate edge cut off holds nothing

**What was decided.** The hold law reads a tabbed wire cut's main cut
against the clamped plate, not against the main cut's own outline. The
clamped plate is the steel the WHOLE path (main cut and tab cut-off)
leaves that reaches past the convex hull of the whole path's kerf. A piece
the main cut leaves is held only if it shares material with that plate;
otherwise the main cut frees it. The finding is the one that exists, "the
tabs do not hold it", and it refuses the post as before.

**What was decided second** (the three geometric misses, unattended
choice of worker-6). A piece the plate holds and that carries the product
is held only on steel the kerf does not cut off: the firm steel of the
plate is the stock's interior one kerf width (`2 x` the widest pass's kerf
offset) in from its own outline and one kerf width clear of the whole
kerf. A product-carrying piece whose holding steel shares nothing with
the firm steel is unanchored: the post is refused by the new finding
"HeldByCutOffSteel". A piece joined to deeper plate steel is anchored and
silent; a piece that frees is judged by the plate rule alone. The check
reads product-carrying pieces only (a bar's loose short end carries none
of the product and must not refuse), and it runs in the plate branch
only (an untabbed cut's outline rule is untouched). "TabsDoNotHold" keeps
precedence: a cut that frees a piece is named as such, not as an unanchored
hold.

**Why.** Before, a piece counted as freed only when it lay inside the main
cut's own filled outline. The tab gap keeps that outline open, so a punch
whose kerf runs off the plate edge on both sides of its tab was "held" by a
sliver of steel that nothing joins to the clamped plate. Reading the whole
path's closed outline instead is not enough either: a punch with its tab at
the floor of a notch facing the plate edge keeps a plug of steel in the
notch, bounded only by kerf and plate edge. The plug lies outside the whole
outline, so "outside the outline" does not mean "joined to the plate".
Steel that the cut and the edge leave wholly inside the hull of the kerf -
the sliver, the plug - is a loose scrap. The plate is clamped away from the
cut, so the steel that reaches past the hull is what holds.

The new law never passes what the old one flagged: a piece inside the main
cut's filled outline lies inside the whole path's outline, which lies
inside the hull, and the plate lies outside the whole outline, so that
piece shares nothing with the plate. A plate that the kerf splits in two
halves past the cut keeps both halves as plate.

**Limits (not judged).**
- *The holding ligament's width.* A dead-end strip one kerf width or less
  wide is refused now (the kerf erodes it from both sides). A strip wider
  than one kerf width still counts as plate however thin its margin: on
  the issue's numbers (punch side at Y-10, kerf to Y-10.33), a plate edge
  at 0.35 mm leaves a 0.02 mm strip that runs on to deeper steel in the
  joined case, and a 0.9 mm dead-end strip holds. The minimum strip width
  is a follow-up (the width law of #8356).
- *Clamping inside the hull.* Steel the cut leaves wholly inside the hull
  of the kerf is never plate, even if it is clamped there. Such a cut is
  refused (fails safe).
- *Steel deeper than one kerf width reads as clamped.* The anchor check
  refuses the steel the kerf erodes from both sides; it cannot see the
  clamps beyond that. A rim bulge whose top stands more than one kerf
  width above the hull, or a dead-end strip wider than one kerf width,
  still reads as plate and the program posts. The three known misses of
  this law (the edge strip cut off at both ends, the round blank's rim
  bulge, the thin cut-off strips) are within one kerf width and are
  refused now; the misses that remain start past it.
- On a punch cut, a freed piece that holds none of the product is worded as a loose scrap
  piece, not "the tabs do not hold it": the product is held, but the
  scrap drops loose. A die cut keeps the one wording: its freed slug holds
  none of the part either, so scrap cannot be told from the slug. The post is
  refused all the same (fails safe).
- The cut-off's later moves change the verdict only through the hull. A
  generated cut-off crosses the tab inside the main cut's hull, so the law
  reads the same with the main cut's kerf alone.

**Considered and dropped.** (1) Treat only the largest piece as the clamped
plate: wrong where the kerf splits the plate frame in two clamped halves.
(2) Test whether a piece touches the stock's outer edge: the sliver and the
plug touch the edge too. (3) A piece outside the whole path's filled outline
is plate (the first version of this fix): misses the notch plug.
For the anchor check: (4) A minimum strip width inside `plate_at`: a
width constant invented for the misses, and it would refuse the thin strip
joined to deep plate steel that must hold (the 5.4005 case of #8356).
(5) The anchor check on every held piece: a bar's loose short end is held
by the plate rule and carries no product; refusing it would break the bar
job. (6) A scale from the stock's own size instead of the kerf: the kerf
is what erodes the steel, so one kerf width is the reading's own scale;
no invented constant.

**Cost to change later.** The anchor check lives in `freed_at`, the firm
zone in `kerf_at` and the refusal in `judge`
(`crates/sim/src/verify/wire/slug.rs`), with the finding
`HeldByCutOffSteel` in `finding.rs`. The pins are
`an_edge_strip_cut_off_at_both_ends_is_refused`,
`a_rim_bulge_past_the_hull_is_refused`,
`a_bar_hangs_on_its_long_end_and_posts` and
`a_thin_strip_joined_to_deep_plate_steel_still_holds`, and the plate
rule's own pins `a_tab_on_a_sliver_cut_off_from_the_plate_holds_nothing`,
`a_tab_on_a_plug_left_in_a_dent_holds_nothing`,
`a_tab_on_either_half_of_a_split_plate_holds` and
`a_loose_scrap_piece_is_named_as_scrap` (sim), and
`a_tab_whose_kerf_runs_off_the_plate_edge_refuses_the_post` and
`a_tab_on_a_plug_left_in_a_notch_refuses_the_post` (app).
