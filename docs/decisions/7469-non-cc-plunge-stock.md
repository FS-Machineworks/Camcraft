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
of the tool (`prior_surface`) stands over material the prior cleared within
one stepdown - the rim must stand too, so a hole that clears the core but
not the rim keeps the conviction. This rides the sure branch of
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
- **The rim descents are not the entry's permission.** The old planner
  also makes straight axial descents at the pocket's rim - in the test
  world at the corner tangent X8 Y-8, one per level (Z22 to 16, Z18 to
  12) - and the law reads standing material under those footprints (the
  corner zones the tool cannot fully clear). The hole's acquit reads the
  staged holes only, and the rim is far outside the centre's clearance
  ring, so a non-CC Pocket program is refused at the rim even with a
  proved hole at the centre. The old planner is out of this issue's
  scope; the correct toolpath (no rim plunges) is the new planner's
  work, and #7469 stays open for it.

Each permission has a test:
`thin_stock.rs a_face_mill_plunge_into_air_is_clean` (air),
`thin_stock.rs a_feed_plunge_into_prism_stock_is_read_against_the_whole_stock`
(cleared = already-cut),
`prior_tests.rs a_center_cut_plunge_down_a_hole_the_prior_cleared_is_acquitted`
(cleared), `prior_reread_tests.rs a_plunge_down_a_proved_hole_stands_down_and_anywhere_else_stands`
(proved hole), and the predrilled_entry suite keeps the drill-proved
entry test (`not_centre_cutting.rs
a_proved_hole_permits_the_entry_but_the_rim_plunges_hold_the_post`): the
hole's acquit stands the centre descents down - no conviction on a
centre move - while the old planner's rim descents still hold the post.

Mutation row (the whole-stock read is really read): with `thin_stock.rs`'
sample guard mutated from `if rapid && !ts.missed.is_some_and(...)` to
`if !ts.missed.is_some_and(...)` (feed descents read the missed zone
only), `cargo test -p camcraft-sim --test reach_laws thin_stock` turns
exactly one test red - `a_feed_plunge_into_prism_stock_is_read_against_the_whole_stock`
(`left: []`, `right: [CenterCutPlunge { at: 0 }]`, exit 101) - and the
other seven stay green. The mutation was reverted; the suite is green
again on the real head.

The no-drill and typed contracts changed with the rule: the planner is
unchanged (the helix still serves the entry, no straight plunge at the
centre), but the straight descents of those entries go down into standing
stock, so the program is now refused before the post and the refusal
names the fault and the place
(`without_the_drill_a_tool_that_is_not_centre_cutting_keeps_the_helix_and_is_refused`,
`a_tool_that_cannot_cut_at_its_centre_keeps_the_asked_helix_and_is_refused`).
The old silence ("one stepdown into what it holds as solid. That is
legal") was the old law's reading of the missed region only; the scope
of #7469 makes that descent a refusal, and the issue stays open for the
correct toolpath (the new planner's ramp or helix entry).