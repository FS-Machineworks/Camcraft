## #8432 - An imported vise with a known mesh error is judged by its real faces

**Decided.** A fixture whose mesh error is recorded (reduced fidelity) and is at
most 0.1 mm is judged by the carried-fixture gate with its real faces instead of
the box round it, on a stock with continuous history. The recorded error only
chooses the judge: at or below the limit the mesh judgement reads; above it,
unknown, or on a stock without continuous history (#8467's second review) the
box verdict stands, and the refusal then says that the box was judged, the
recorded error or the stock, and what helps: a larger facet budget and a new
import, or a finer export from the CAD system. The limit is the constant
`MESH_JUDGE_MAX_CHORD` (0.1) in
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
and all, and the proof the review asked for is that no line moves. Pinned by
`a_lip_on_a_column_line_is_refused_whatever_the_recorded_mesh_error` and
`the_clear_nest_on_open_stock_keeps_the_box_with_a_recorded_error`.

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

**The wall on stock without history (the BLOCKER of #8467's second review).**
The review of 08e783992b measured a side wall standing in the part by 0.05 to
0.175 mm on a carried stock without continuous history: the boundary scan
returns at once there, only the column lines and the rectangles between them
judge, and a wall that reaches no column line is not seen - the gate was empty
at a 0.1 mm recorded error, while `main` refuses it (its code keeps the box for
each recorded error). One rule closes the class: a fixture with a recorded
error keeps the box on a stock without continuous history (`has_continuous_history`
false inside the box branch of `fixture_depth`). A stock with history still
judges the real faces at the recorded error - the review's flipped-hat probe
refuses a wall from 0.025 mm. The no-error column of the review's table is the
same hole on `main` today (#8503, its own issue); this PR does not change it.
Pinned by `a_side_wall_in_the_part_on_open_stock_is_refused_with_a_recorded_error`
and the 0.1 mm row of `a_lip_on_a_column_line_is_refused_whatever_the_recorded_mesh_error`.

**What this change lets through, with its size.** On a stock with continuous
history a fixture with a recorded error of at most 0.1 mm is judged by its real
faces: real steel can stand in the part by up to the recorded error plus the
0.01 mm contact tolerance and the gate stays empty. Measured (the second
review, on `flipped_hat()`): a round pin of radius 20 mm with 32 sides on a
plate, the facets only touching, the round surface of the real pin 0.096 mm in
the part - the gate is empty at a 0.1 mm error and refuses at 0.11 mm. A vise
has flat jaws and `seat_check_inside` already allows the known error at an
uncut stock, so this reads as a good choice; #8432 says the maintainer decides
a change that loosens a safety check, so one `ASK:` went to the maintainer
session (the comment on this PR).

**The visible warning on the accepted post (#8467, the maintainer's answer).**
The maintainer accepted the change above with a visible warning (his line on
PR #8467: the warning "names the recorded error, it is shown where the post is
accepted, and a test pins it"). So one carried fixture whose real faces judged
the verdict the post accepted now rides a warning line: `setup '<name>':
fixture '<name>' was judged by its real faces against the stock carried from
setup '<name>'; the recorded mesh error is <c> mm, so real steel can stand in
the part by up to about that error`. It travels the two channels the seat
check (#8305) uses: the gate report (`GateReport::warnings`, stable kind
`fixture_mesh_judged`, and `GateReport::mesh_judged` for the per-setup read)
and the accepted post itself (`Posted::warnings`, kind `fixture_mesh_error`),
so every surface that reports the post shows it. One scan of
`carried_fixture_verdicts` gives the refusals and the warnings together - no
second history read. A fixture with no recorded error (the default fidelity)
warns nothing: there is no error to name. Pinned by
`the_accepted_mesh_judged_nest_warns_with_its_recorded_error` and
`the_full_fidelity_nest_warns_no_mesh_error`.

**Cost to change later.** Small: the limit is one constant, and no tolerance
moves with it. Moving the limit, or re-opening a widening with its own pins, is
a short diff; the pins above are the ones that turn red. The warning text is
one format string in `carried_fixture_verdicts_with`.