## #9675, #9642 - More broken outlines give no Auto side

**What was decided.** `unsure_roles` finds four more kinds of broken outline.
Each new rule only adds refusals: a chain that was unsure stays unsure.

- **Corners that are open wide (#9675, drawing 1).** In a good plate, two broken
  pieces are one outline when their free ends stand within half of the size of
  the smaller piece. Before, the limit was 1 mm. These pieces are left out: a
  line across a part whose ends stand on the rim (a bend line), the centre line
  of a part, and a centre mark that is drawn from its middle.
- **A centre mark has like lines on the two sides of its middle (#9675,
  drawing 2).** Two sides that meet in a corner are no centre mark.
- **A circle on a side takes the side not away (#9675, drawing 3).** A line
  through the middle of a part is the centre line of the part only when a
  second line of the same mark crosses it there, or when no other piece ends
  within its length. A line that ends near the rim can have parallel lines
  beside it (a row of slots).
- **An outline that lost a whole piece (#9642).** Arcs of one circle, a quarter
  turn or more, are read as the full circle. An outline that turns a half turn
  or less is read with its copy, turned by a half turn about the middle between
  its outer free ends: a half arc makes the circle, two sides make the
  rectangle. An outline that turns more is read with the corner in which its two
  last sides meet. A closed chain that is fully inside the convex hull of these
  points is unsure.
- **An outline goes round only what it can enclose.** A line that is drawn in a
  part goes round nothing outside of the part. A line that is drawn outside of
  a loop goes round a hole in the loop only when it goes round the loop too.
- A Laser Profile with picks that is now refused gets one more entry in its
  stamp, as the other cuts do. Its old program reads Stale and does not post.

**Why.** In each of these drawings a hole or an island was cut on the wrong side
without a word.

**Considered and dropped.**

- No Auto side at all while the profile has an open chain (issue #9642). Each
  good drawing with a centre line or a bend line would then be refused.
- All broken pieces inside one loop read together. Bend lines that do not reach
  the rim would then make the holes of a good sheet unsure.
- The closed line itself in place of the convex hull. With more than two free
  ends, the order of the pieces is not known.
- The half turn for each outline. The copy of a nearly closed outline stands
  beside it, and a good part there would be refused.

**What it changes for the user.** These good drawings are refused more. The
way out is an explicit side.

- A pitch circle that is drawn as many short arcs, with a bore in it.
- A centre mark of two lines in the form of an L, with a hole between them.
- Bend lines on four sides that stop more than 1 mm before the rim.
- Parts beside an L-shaped mark for the corner of the sheet.
- A dimension between two holes that is drawn as lines inside the part, with a
  third hole between the two.
- A part, or a hole, fully inside the circle of an open arc of a quarter turn or
  more, for example the arc of an angle dimension.

**Known limit.** These holes still read as an outside:

- the pieces that are left have wide gaps, and cover half of the directions or
  less, for example a plate of 100 x 60 that lost its fillets of radius 25;
- one straight side, or an arc of less than a quarter turn, is all that is left;
- the lost half was larger than the half that is left.

**Cost to change later.** Small. The rules are in `far.rs`, `lost.rs` and
`marks.rs` of `sketch_chains`, and the tests in `surround_far.rs` and
`surround_lost.rs`.
