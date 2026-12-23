## #8432 - An imported vise with a known mesh error is judged by its real faces

**Decided.** A fixture whose mesh error is recorded (reduced fidelity) and is at
most 0.1 mm is judged by the carried-fixture gate with its real faces instead of
the box round it. The recorded error only chooses the judge: at or below the
limit the mesh judgement reads, above it or unknown the box verdict stands, and
the refusal then says that the box was judged, the recorded error, and what
helps: a larger facet budget and a new import, or a finer export from the CAD
system. The limit is the constant `MESH_JUDGE_MAX_CHORD` (0.1) in
`crates/app/src/fixture_carried.rs`. Every line of the mesh judgement and every
rectangle trim keeps `CARRIED_CONTACT_TOL` (0.01 mm): the error never widens a
contact allowance.

**Why.** The issue records the correct job refused: a vise imported as one closed
mesh with a recorded mesh error was judged by the box round the whole vise, and
that box fills the space between the jaws - "5.00 mm deep" (the jaw height) on a
job that holds the part correctly. The same vise with no recorded error posts.
The mesh already carries the real faces; the recorded error says how far they can
be trusted. Letting the mesh judge at that error - with every tolerance where it
was - makes the correct job post, and the box stays the verdict above the limit.

**The first cut's widening, and why it is gone (the BLOCKER of #8467's review).**
The first cut joined the error to the SIDEWAYS contact allowance only: the four
lines beside each column's line and the trim of the rectangles between the
columns sat at `CARRIED_CONTACT_TOL + error` (the `side` parameter of
`crates/app/src/fixture_carried_mesh.rs`). The review of that cut measured a lip
on a column's line: on stock without continuous history (source-only model
stock) the boundary scan returns at once, the widening is the only defence, and
a lip up to twice the tolerance plus the error wide (0.22 mm at a 0.1 mm error)
centred on the column's line misses all four widened lines - one clear line
acquits the column and the lip posts 4 mm into the part. At `side = 0.0` every
such lip is refused at its depth. The widening is therefore removed, parameter
and all: the refusal is kept wherever it is not proven safe, and the proof the
review asked for is that no line moves. Pinned by
`a_lip_on_a_column_line_is_refused_whatever_the_recorded_mesh_error` and
`the_clear_nest_posts_on_open_stock_with_a_recorded_error`.

**Considered and dropped.**
- Keeping the widening for the stock with continuous history only: dropped -
  the review's 44 probe cases read the same verdict with and without the
  widening where history exists, so the parameter could only ever matter on the
  stock without history, where it is the BLOCKER itself.
- Widening every contact tolerance, the depth verdicts included: dropped - the
  issue says "sideways only", and a widened depth verdict would let a floor or a
  lip buried in the part post. Pinned by
  `a_nest_0_15_mm_into_the_stock_is_refused_past_the_mesh_error`.
- A larger limit, or no limit at all: dropped - the issue proposes 0.1 mm; past
  it the faces are no longer the shape, and the box is the honest verdict.
- Joining the seat check (`seat_check_inside`) to any widening: dropped as out
  of scope - the seat check judges at the standard tolerance, with its own
  allowance law untouched. With the widening gone, both doors read the same
  tolerance by construction.

**Cost to change later.** Small: the limit is one constant, and no tolerance
moves with it. Moving the limit, or re-opening a widening with its own pins, is
a short diff; the pins above are the ones that turn red.