## #9675, #9642 - An open piece is a side unless it has a proof that it is a mark

**What was decided.** `unsure_roles` refuses when it is not sure. The first
version of this repair looked for reasons to refuse, so each drawing that it did
not know was "sure". The coordinator turned the rule round
(https://github.com/NeoTech/Camcraft/pull/9707#issuecomment-8160553938).

1. Lines that go straight on over a common end are one line, and arcs of one
   circle that meet are one arc. A side in two halves reads as one side.
2. An open piece is harmless only with a proof from this closed list:
   - a centre mark: two lines of one length that cross at a right angle in the
     middle of both;
   - a bend line: its two ends stand within 1 mm of the rim of one closed chain,
     and its middle is inside of this chain and more than 1 mm from the rim;
   - the centre line of one closed chain: it goes through the middle of the
     chain, and goes past the rim by the same length on its two sides, at most
     half of its length in the chain;
   - a speck: linked pieces of less than 2 mm in all, with no other open piece
     within three times this length.

   Two proofs hold for one chain only: a line along the rim of the chain, and a
   dimension whose two extension lines are in line with the two outer sides of
   the chain.
3. No proof is read for a piece that can be a side together with other open
   pieces, or whose run is itself an outline with a gap. In doubt the answer is
   "not sure" (https://github.com/NeoTech/Camcraft/pull/9707#issuecomment-8179232857,
   https://github.com/NeoTech/Camcraft/pull/9707#issuecomment-8179888632). One place
   asks this, `gate.rs`: each proof takes a `Loose`, and only `gate.rs` makes one. So
   a new proof cannot go round the question. The piece gets no proof when:
   - one of its ends stands within 3 mm of an end of another open piece that is not
     on the same straight line (for a centre line, also within a quarter of its
     length);
   - it goes round a closed chain together with others: the chain is on one side of
     each of three of them, no two of the three cross, and they leave no more than
     one side open;
   - its run of linked pieces goes round the chain.
4. Each other open piece can be a side. The size of a gap decides nothing. A
   closed chain is unsure when one of these is true:
   - more than half of its rim is in the convex hull of all such pieces;
   - it is fully inside these pieces when a lost piece is put back: the circle of
     an arc, the half turn of an open half, the corner where two sides meet;
   - it stands straight out from a side of a run that is open wide, at any
     distance;
   - it is between the two lines on which an arc of a half turn or less goes on.

   Pieces that are all on one straight line are no outline, because a line has no
   inside. When one corner of two lines is all that there is, a chain that the line
   of one of them goes through, past its ends, is not straight out from the corner:
   an outline without an inner corner stands on one side of each of its lines.
5. An outline does not cross a closed chain. So only the pieces that are directly
   in the same closed chain count for a chain in it. When a side goes through a
   chain, that chain is unsure. When a side only ends in a chain, all that stands
   in this chain is unsure.
6. A chain in an unsure chain is unsure.

A Laser Profile with picks that is now refused gets one more entry in its stamp,
as the other cuts do. Its old program reads Stale and does not post.

**Why.** In each drawing of the two issues, of the review and of the pre-read, a
hole or an island was cut on the wrong side without a word.

**The two proofs that are more than the examples of the order.** Tests of good
drawings that exist need them.

- The speck: `a_sheet_with_many_holes_and_lines_is_read_fast` has 5000 text
  strokes of 1.8 mm between 2000 holes, and all holes must stay sure.
- The line along the rim and the dimension:
  `lines_along_the_sides_of_a_part_are_no_outline_round_it`,
  `a_part_with_two_sides_drawn_again_is_sure` and `a_part_with_dimensions_is_sure`.

**Where the question of item 3 is asked in a narrower way.** Tests of good drawings
that exist need it. The coordinator is asked on the PR to confirm it.

- The two equal lines of a centre mark, and specks, are asked about their ends
  only: `a_sheet_of_parts_with_centre_marks_is_sure` and
  `a_sheet_with_many_holes_and_lines_is_read_fast`. The marks of the parts round a
  part go round it too.
- Two centre lines of different lengths that cross in the middle of both count as
  round a chain only when neighbours end nearer to each other than they are long:
  `parts_with_marks_of_two_lengths_are_sure`.
- A bend line between two inner corners of the rim, the fold of a flap, is asked
  about its ends only: `the_bend_lines_of_a_good_sheet_make_no_window`.

**Removed.** The special case for an opening whose middle is on a piece
(`with_openings` in `lost.rs`). No test needed it, and without it more is refused.
Two sides that meet at 180 degrees, less 0.001 radian, have no corner: rounding
decided the answer there, and it changed with the angle of the drawing.

**Considered and dropped.**

- One more exception for each proof that a review found open. The three proofs
  failed in the same way, so the question is asked before each proof.
- "Goes round" for two lines. Each sheet with two parallel bend lines and a hole
  between them would be refused.

- A repair of each of the six drawings of the review alone. The next drawing
  that the rules do not know would be cut on the wrong side again.
- A single loose line refuses each chain straight out from it. Eleven tests of
  good drawings in `crates/app/tests/` have a hole or a part beside one open line
  (`plate_dxf` in `contour_dxf_sketch.rs` is one), and they must keep their Auto
  side. An outline of which only one straight side is left has the same geometry,
  so no proof can tell the two apart.
- One loose corner of two lines refuses each chain straight out from it, also a
  chain across the line of one of them. Four tests of the arrows of a chamfer
  (`crates/ui/src/chamfer_side_viz_tests.rs`) have a plate with a bore beside such
  a corner, and it must keep its Auto side. The proof is for exactly one corner:
  with a third open piece, or a gap in the corner, the chain is refused.
- The angle that the pieces cover, seen from the chain. It depends on the gaps.
  The convex hull contains each chain that this angle finds.
- No Auto side at all while the drawing has an open piece without a proof. The
  tests for a good hole beside a broken window, and for a good part beside a
  broken outline, need their Auto side.

**What it changes for the user.** These good drawings are refused. The way out is
an explicit side, or a drawing without the lines.

- A bolt pattern whose holes share their centre lines: the holes, and a bore
  between them.
- A centre mark whose two lines have different lengths and go far past the rim, a
  mark in the form of an L, and a mark with three lines.
- A centre line that is longer on one side, or that goes through a chain that is
  not symmetric.
- Bend lines that stop more than 1 mm before the rim, or that a cutout breaks.
- Three bend lines or centre lines round a hole that do not cross, for example the
  bends of a box whose corners stop before they meet, and bends that meet at a
  corner. Bend lines that cross each other stay marks.
- Parts that stand near each other, when the ends of their centre lines come within
  3 mm of each other, or their centre lines of different lengths go round a part.
- A dimension with a piece that is not between its extension lines, or that also
  stands beside the part.
- A chain that a loose line goes through, and all that stands in a chain in which a
  loose line ends.
- Two or more loose lines in one closed chain, or outside of all: each part and
  each hole straight out from one of them. Examples are dimension lines without
  their extension lines, leaders and cut lines that are not along a side. One
  loose line alone refuses nothing.
- A dimension that is wider or narrower than the part, or that measures over two
  or more parts, and a dimension inside a part.
- Dimensions at two or more parts: a part between them.
- An open slit or an engraving in lines longer than 2 mm in a plate: the holes
  between the lines and straight out from them.
- A part or a hole in the circle of an open arc or in front of it, for example the
  arc of an angle dimension or a pitch circle in short arcs.
- A good part beside a broken outline that has wide open corners or lost sides,
  when the part stands straight out from a side.

**Known limit.** A hole still reads as an outside in these drawings of #9642:

- one straight side is all that is left of the outline;
- a lug or a tab is lost in full, and the outline without it looks whole: a hole
  that stood in the lug is outside of all that is left;
- each side of the outline has a mark of its own length across its middle, as the
  centre marks of a sheet of parts have: the two drawings are the same;
- two parallel sides are all that is left in a plate, and their ends stand on its
  rim: they read as two bend lines;
- half of the sides of the outline or more are lost, and the hole is not straight
  out from a side that is left and not in the opening between them. Examples are
  a hexagon of which two sides are left, and an L-shaped plate of which
  only the two sides of its inner corner are left;
- two sides that meet are all that is left of an outline with an inner corner, and
  the hole stands across the line of one of them;
- one side and pieces far from the hole are left, and the side reads as a mark: a circle
  stands in its middle and the side goes past it by its radius or less, or a mark
  of the same length crosses it there, or its two ends stand on the rim of a plate;
- the three sides of a tab are all that is left, and a pocket below the tab is
  exactly as wide as the tab: the tab reads as a dimension of the pocket;
- only pieces of less than 2 mm are left, each one alone;
- the outline is lost in full.

**Cost to change later.** Small. The proofs are in `marks.rs`, `reach.rs`
and `dimension.rs` of `sketch_chains`, the question before them in `gate.rs` and
`go_round.rs`, the reading in `reach.rs`, `beside.rs` and `lost.rs`, and the tests in
`surround_gate.rs`, `surround_same.rs`, `surround_same_good.rs`, `surround_forms.rs`, `surround_far.rs` and
`surround_lost.rs`.
