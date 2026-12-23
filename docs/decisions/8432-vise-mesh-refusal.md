## #8432 - An imported vise with a known mesh error is judged by its real faces

**Decided.** A fixture whose mesh error is recorded (reduced fidelity) and is at
most 0.1 mm is judged by the carried-fixture gate with its real faces instead of
the box round it. The recorded error joins the SIDEWAYS contact allowance only:
the four lines beside each column's line, and the trim of the rectangles between
the columns, sit at `CARRIED_CONTACT_TOL + error` (0.01 + the error) instead of
0.01. Every depth verdict keeps the standard 0.01 mm: the box-depth gate, the
contact threshold on a column, the reach gate and the prism's floor/top allowance
between the columns. An unknown error, or one past 0.1 mm, keeps the box verdict,
and the refusal then says that the box was judged, the recorded error, and what
helps: a larger facet budget and a new import, or a finer export from the CAD
system. The limit is the constant `MESH_JUDGE_MAX_CHORD` (0.1) in
`crates/app/src/fixture_carried.rs`; the widening is the one `side` parameter
threaded through the mesh judgement in `crates/app/src/fixture_carried_mesh.rs`.

**Why.** The issue records the correct job refused: a vise imported as one closed
mesh with a recorded mesh error was judged by the box round the whole vise, and
that box fills the space between the jaws - "5.00 mm deep" (the jaw height) on a
job that holds the part correctly. The same vise with no recorded error posts.
The mesh already carries the real faces; the recorded error says how far they can
be trusted. Joining the error to the sideways allowance lets the correct job post
while a bite deeper than the error still refuses, which is the change the issue
proposes and asks a decision on (Autonomous always: the proposed option is taken,
recorded here; the maintainer can intercept before the merge).

**The safety trade-off, stated plainly.** A vise that is in the part by less than
its own mesh error posts - the issue's own note. The widening is sideways only on
purpose: a nest floor, a lip or a jaw standing more than 0.01 mm into the part in
Z is still refused whatever the recorded error, so the depth of a wrong hold can
never be excused by a coarse mesh. The 0.1 mm limit is the issue's proposal; a
larger or unknown error keeps the box, the conservative verdict.

**Considered and dropped.**
- Widening every contact tolerance, the depth verdicts included, by the error:
  dropped - the issue says "sideways only", and a widened depth verdict would
  let a floor or a lip buried in the part post. Pinned by
  `a_nest_0_15_mm_into_the_stock_is_refused_past_the_mesh_error`.
- A larger limit, or no limit at all: dropped - the issue proposes 0.1 mm; past
  it the faces are no longer the shape, and the box is the honest verdict.
- Joining the seat check (`seat_check_inside`) to the same widening: dropped as
  out of scope - the issue is the carried-fixture refusal at the post gate. The
  seat check keeps judging at the standard tolerance (it passes 0.0 for the
  error), with its own allowance law untouched.
- Forcing a sharp lateral cutoff at exactly 0.01 + error: dropped - the cutoff
  is emergent from the column sampling, and forcing it would change the contact
  semantics beyond the proposal. A sideways bite at or below 0.01 + error is
  always acquit (a nudge line reads clear beside the jaw face); a bite past it
  refuses whenever the column grid puts a centre between the face and
  face + error, which is how the issue's 0.15 mm trial row refused in its vise
  geometry; a bite well past the error always refuses (pinned at 3 mm by
  `a_nest_3_mm_into_the_stock_is_refused`).

**Cost to change later.** Small: the limit is one constant, the widening one
parameter. Moving the limit, or extending the widening to a depth verdict, is a
short diff plus one pin each; the pins above are the ones that turn red.