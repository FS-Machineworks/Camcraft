## #7469 - a non-centre-cutting feed plunge into standing stock is refused before the post

**What was decided.** The verification law of #5681 (`thin_stock.rs`) was
extended into one rule instead of a second rule: `ThinStock.missed` became
`Option<&Region>` (`None` = prism stock, which box stock is), and the feed
descent of a tool that is not centre-cutting is now judged against the
**whole stock**, not only against the region the earlier cuts missed. The
old law's rapid-only read of the missed zone is unchanged, and a
centre-cutting tool still skips the feed descent entirely. The generator
(`generate.rs`) now hands the law the stock context for prism stock, which
it previously dropped with a `zip` that yielded `None` for box stock.

A second wiring gap kept the law silent for the issue's own job: a
stock-source operation (`"src": "stock"`) never reached the law at all,
because `resolve_stock_context` computes the judged stock only for a
non-stock source. For that operation the material *is* the stock, so the
verify context now falls back to the material's facets for
`SrcRef::Stock` - the same pattern the file already uses for the narrow
stock read. Without this the #7469 fixture passed end to end with only the
advisory `StrategyFallback` note, while the fix's own law tests passed:
the law was never given the stock.

A prior-operation conviction over a feed descent of a non-centre-cutting
tool (`Warning::CenterCutPlunge`) is acquitted only when the **full disc**
of the tool (`prior_surface`) stands at or below the descent's tip (within
`z_tol`) - over material the prior cleared, the rim standing over it too,
so a hole that clears the core but not the rim keeps the conviction. The
limit is the tolerance, not a stepdown: the code permits no depth of
descend below the prior surface. This rides the sure branch of
`acquit_dives`; it deliberately does **not** ride the setup_sure branch:
carried stock has no sure grid (#7236 doctrine), and a post-holding
finding over carried stock keeps its conviction.

The refusal names the operation, the tool and the place: a new
`plunge_named` appends `- tool <name>, plunge at X<..> Y<..> Z<..>` to the
CenterCutPlunge warning in the live post-warning branch and to the MCP
verify finding. The held-refusal text is untouched: a kept refusal names
its own generation's moves, not the current path's.

A stamp salt (`stamp_7469.rs`) makes caches written before this change
read stale for every area kind the law reads (Pocket3D, Pocket, Slot,
Adaptive2D, Offset2D, Circular, TrochoidalSlot - the seven `Mode::Area`
kinds) under a tool that is not centre-cutting, so an old cache cannot
post the program this law now refuses. The salt covers exactly the law's
reach: a kind the law convicts but the salt misses would keep posting its
pre-fix path with its pre-fix (silent) warnings.

**Why.** The issue's job (2D Adaptive, D8 non-centre-cutting mill, box
stock) posted a vertical feed `G1 ... Z6.5 F300` into the remaining stock
at the rim (X32.885 Y8.54) - a gouge-class silent wrong answer under the
Prime Directive. Two causes: box stock never reached the law at all (the
`zip` dropped it), and even when the law ran it skipped in-footprint
samples. The fix refuses the program before the post; it does not change
the old planner (#4895 decision stands, issue scope).

**What was considered and dropped.**
- A second, separate law for feed plunges: dropped - the scope says one
  rule with #5681, and the missed-region read stays one code path.
- Acquitting on the inner disc (`prior_plunge_surface`): dropped - a hole
  that clears the core but not the rim would silently acquit a rim dive,
  which is exactly the issue's failure. The full-disc read is the
  conservative one.
- A setup_sure acquittal for carried stock: dropped - #7236: carried stock
  has no sure grid; the stricter reading keeps the conviction.
- Enriching the held-refusal text: dropped - its move indices name the
  earlier generation's path, not the current one; a wrong place is worse
  than no place.
- Changing the old planner to ramp or helix instead of refusing: out of
  scope (the issue stays open for the correct toolpath via the new
  planner); the refusal is the safe output today.

**Cost to change later.** The law reads the whole stock for every feed
descent of a non-centre-cutting tool in area modes; a stock with many
facets makes that read longer (one metal-between test per footprint
sample). If that ever matters, the missed-region fast path can be widened
rather than the rule split. The salt is scoped to the seven area kinds and
one tool property; changing its reach is a small edit in `stamp_7469.rs`
(`applies`), and its test pins each kind.

**Air, pre-drilled and already-cut plunges stay permitted** (issue scope):
the law convicts only a descent with standing metal between the tip and
the surface, and the prior-clearance acquittal above keeps a dive over
material a previous operation cleared.

A plunge **down a hole a Drill ahead proved open** for this tool is also
permitted, and the permission reads the proof itself rather than re-reading
the stock: every arm that reads the proof (Pocket, Adaptive2D, Slot,
Pocket3D) stages its proved holes (centre, proved floor) into a list the
verify tail reads (`prior_reread::acquit_plunges_in_proved_holes`), and a
non-rapid descent whose centre stands within the proof's own clearance ring
(`ENTRY_CLEARANCE`, 0.1 mm) of a staged hole centre, with its tip at or
above the proved floor (− Z_TOL), has its `CenterCutPlunge` conviction stand
down. Design points:

- **Staged at proof time, not at the verify tail.** The prior grid is
  mutated between the proof (`ls.remaining`, `ls.carry_need`) and the tail;
  a tail-time re-read of the hole could read the level-cut surface instead
  of the drill floor and acquit wrongly. The staged list captures exactly
  the state the planner proved.
- **A typed entry point is not in the list.** #1449: a tool that is not
  centre-cutting goes straight down only a hole a drilling operation ahead
  proves open, not one that rides the user's word. `predrilled_typed::with_typed`
  adds the typed hole afterwards; the staged list is the pre-typed one.
- **A proved hole is open over the tool's disc plus the clearance ring**,
  so a descent within the ring of the centre has its whole disc in the
  proved air. Fail-closed: empty list, unreadable move, rapid or non-descent
  all keep the conviction.
- **Yawed paths stage nothing.** The path is transformed after planning
  while staged centres are pre-transform, so under yaw nothing is staged
  and the convictions stand (fail-closed).
- **The rim descents are read, but the planner's own sliver is not
  convicted.** The old planner also makes straight axial descents at the
  pocket's rim - in the test world at the corner tangent X8 Y-8, one per
  level (Z22 to 16, Z18 to 12). The law reads standing material under
  those footprints, and the hole's acquit reads the staged holes only.
  But the Zigzag rows end 0.01 mm short of the wall, so the wall pass's
  dive at its start stands on a sliver of at most 0.0142 mm that no row
  reached (`FEED_RIM_MARGIN` in `thin_stock.rs` exempts it - tank-jay
  measured 0.040 mm2 of it, all beyond R - 0.02, in the test world). A
  rim descent into real standing stock is still refused: the job of
  #7469 stands 3.60 mm2 at this margin and is refused at the same place.
  The old planner is out of this issue's scope; the correct toolpath (no
  rim plunges) is the new planner's work, and #7469 stays open for it.

Each permission has a test:
`thin_stock.rs a_face_mill_plunge_into_air_is_clean` (air),
`thin_stock.rs a_feed_plunge_into_prism_stock_is_read_against_the_whole_stock`
(cleared = already-cut),
`prior_center_cut_tests.rs a_center_cut_plunge_down_a_hole_the_prior_cleared_is_acquitted`
(cleared), `prior_reread_tests.rs a_plunge_down_a_proved_hole_stands_down_and_anywhere_else_stands`
(proved hole), and the predrilled_entry suite keeps main's drill-proved
entry test (`not_centre_cutting.rs
a_tool_that_is_not_centre_cutting_plunges_down_a_drilled_hole_and_posts`):
the Zigzag Pocket with the proved hole posts end to end - the hole's
acquit stands the centre descents down, and the rim descents find only
the planner's sliver, which `FEED_RIM_MARGIN` exempts. This test is also
the pin tank-jay asked for: with the rim margin removed it goes red
again (measured: 27 of 27 Zigzag pockets refused).

Mutation row (the whole-stock read is really read): with `thin_stock.rs`'
sample guard mutated from `if rapid && !ts.missed.is_some_and(...)` to
`if !ts.missed.is_some_and(...)` (feed descents read the missed zone
only), `cargo test -p camcraft-sim --test reach_laws thin_stock` turns
exactly one test red - `a_feed_plunge_into_prism_stock_is_read_against_the_whole_stock`
(`left: []`, `right: [CenterCutPlunge { at: 0 }]`, exit 101) - and the
other seven stay green. The mutation was reverted; the suite is green
again on the real head.

The no-drill and typed contracts are main's, unchanged: the planner is
unchanged (the helix still serves the entry, no straight plunge at the
centre) and the programs post
(`without_the_drill_a_tool_that_is_not_centre_cutting_never_plunges`,
`a_tool_that_cannot_cut_at_its_centre_keeps_the_asked_helix_over_a_typed_hole`).
The draft head had changed these three tests to expect a refusal, on the
reading that the rim descents go "straight down into standing stock";
that stock is the planner's 0.014 mm sliver, and the refusal was false
(tank-jay, comment 8084526389). With `FEED_RIM_MARGIN` the three tests
are back to their base state and post, and the issue's job - a real
plunge into standing stock - is refused as before.

**Pre-read repairs (author's decisions before the one push).** A pre-read
of the draft head (comment 8083218094) named six points; each was taken
in the tree before the push, each fail-closed:

- **The proved-holes staging is gated on the sure grid.** All four
  generate arms staged the holes from `verify_prior.get()` (the
  center-sampled grid), which succeeds on a carried stock too - while the
  documented policy (#7236, `prior_reread.rs`) says an unjudged plunge
  over carried stock is never clean. The staging condition at every arm
  is now `yaw_ctx.is_none() && verify_prior.sure().is_some()`: no sure
  grid, no staged holes, the convictions stand.
- **The holes acquittal reads only a straight axial feed descent.**
  `acquit_plunges_in_proved_holes` gains the law's own axiality guard
  (`m.arc.is_none()` and the lateral offset within `Z_TOL`), as the
  thin-stock law and the prior acquittal already read: an arc or a
  leaning descent is no plunge the proof spoke to, and it keeps its
  conviction.
- **A Slot with a curve or a round floor stages nothing.** The Slot arm
  staged holes its read path never reads (`slot_round` keeps its own
  entry), so the staging is gated on `curve.is_none() &&
  *floor_radius <= 0.0` (a NaN floor radius reads false: fail-closed).
- **The 400-line law.** `acquit_center_cut_by_prior` and its five pins
  moved out of `prior.rs`/`prior_tests.rs` (both back to their base
  state) into the new modules `prior_center_cut.rs` and
  `prior_center_cut_tests.rs`; `plunge_named`/`op_entry` moved out of
  `first_traverse_live.rs` (447 lines at the draft head) into the new
  `plunge_text.rs`. The re-export paths (`verify::acquit_center_cut_by_prior`,
  `operation::plunge_named`) are unchanged, so no call site moved.
- **The UI card's advice names what helps.** `causes_words.rs` advised
  "use a ramp or a helix entry, or a centre-cutting tool" for
  `CenterCutPlunge`; since this issue's own law convicts a Helix or Ramp
  entry's first level too, the advice is now "use a centre-cutting tool,
  or a pre-drilled hole". No test pinned the old string.
- **The thin-stock proof is main's own pins, run at this head.** The
  coordinator's check (ORDER 187490): a job in the #5681 thin-stock zone
  that main refuses with `CenterCutPlunge` must still be refused here.
  Those jobs already exist and this PR does not touch them
  (`air_stock_tests.rs the_post_gate_convicts_a_footprint_only_air_entry_through_the_skirt`
  and `..._offset2d_entry_through_the_flange`, both `blocks_post`); they
  are run at the head and named in the PR's evidence rows. No earlier op
  and no Drill stand behind either job, so neither new acquittal can
  fire on them.

**Pre-push blocker repair (ORDER 188191; tank-jay's measured pre-check,
comment 8084526389).** The whole-stock feed read convicted the planner's
own wall hand-off sliver: a Zigzag Pocket's rows end 0.01 mm short of the
wall, the wall pass dives 0.0141 mm from the row's end, and at
R - 0.01 mm the law found the sliver and refused 27 of 27 Zigzag Pocket
jobs that main posts. The repair, taken as measured:

- **`FEED_RIM_MARGIN` (0.02 mm) on the feed descent's disc read**
  (`thin_stock.rs`): the descent's radius is
  `R - max(tightened(gouge_tol), 0.02)`, never wider than the rapid's
  read, so the feed law only loosens. The margin is wider than the
  planner's wall margin diagonal (0.0142 mm); a real plunge keeps far
  more metal than the margin removes (the job of #7469: 3.60 mm2, still
  refused at the same place; `reach_laws thin_stock` 8 of 8).
- **The three tests are back to their base state** (two in
  `not_centre_cutting.rs`, one in `typed.rs`): the restored
  `a_tool_that_is_not_centre_cutting_plunges_down_a_drilled_hole_and_posts`
  is the pin that a Zigzag Pocket with a proved hole posts; with the
  margin removed it goes red again (measured both ways by tank-jay).
- **A second tool diameter in the pin is not covered** (tank-jay's
  suggestion): the predrilled world's drills are DR-0400/DR-0600, and a
  Ø6 non-CC mill needs a wider proved hole than the world has. The CLI
  fixture covers the Ø8 refusal direction. Recorded here, not taken.
- **The stamp test's final block turned with the law**
  (`stamp_7469.rs`): its world is a plain Zigzag Pocket whose only
  metal at the wall hand-off dive is the planner's sliver - one of the
  27 the ORDER names. It expected the law to refuse that world; with
  the margin the world posts, which is the ordered behaviour. The block
  now pins the regenerated world posting with the stale verdict cleared.
  The refusal direction on metal wider than the margin stays pinned by
  the CLI fixture (`non_cc_plunge_7469`) and the new sim pin
  (`reach_laws thin_stock`), both green on the final tree. No parameter
  knob of that world shape leaves metal wider than the margin at a
  dive: the rows clear everything the disc reaches, and a ridge left by
  a stepover wider than the diameter only touches the disc tangentially,
  inside the margin.
- **SHOULD-FIX from the same pre-check, recorded:** a tilted operation's
  job is not read by this law (main has it too) - that is #9159, named
  in the PR body under "What remains". And no app-level pin holds the
  two acquittals individually (each hides the loss of the other); the
  row that would hold the first (a Waterline Pocket with a
  centre-cutting tool ahead, then a Zigzag Pocket with Stock to leave
  0.5 and the other tool) is recorded here for a follow-up, not taken
  before the push.
