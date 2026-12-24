## #8184 - V2 2D Contour: the turning-point blends

**What was decided.**

1. **A blend stage after the finish stage** (`crates/pathkernel/src/finish/blend.rs`,
   `finish::blend`). The contour recipe runs it when it is given a blend
   radius (`ContourRecipe::blend`), after the finish and before the entry
   and the fit. The finish stage itself does not change: it proves the
   sharp lap and its leads as before, and every recipe without a radius
   gives the same plan.
2. **A blend is the opening of the lap area by the radius.** The blended
   lap runs on a loop of the morphological opening (shrink by the radius,
   grow back by it) of the cutter-centre area at leave 0. Each turn of the
   lap that is sharper than the radius then rides an arc of the radius,
   tangent to the lap on both sides: a line-to-line corner, a corner next to
   a round, and a round smaller than the radius. A round at least as large
   as the radius, a straight edge and a turn toward the part (a reflex
   corner of the area) stay as they are. The arcs are flattened to 0.5 um
   so that the fit takes each one as one G2/G3.
3. **The laws of the stage.** Each one refuses the recipe by name, with
   its place:
   - every piece that the opening cuts off deeper than the tolerance is one
     turn: it meets the lap in one run that turns left (toward the air) at
     each joint, by less than a half turn. A narrow passage, a spur, a
     reversal, or a loop that the opening loses is `BLEND_NO_FIT`;
   - each lap keeps its start and its end, where the leads that the finish
     proved meet it. A blend that reaches either one is `BLEND_AT_SEAM`;
   - the blended lap stays in the cutter-centre area within the plan
     tolerance (`BLEND_CUTS_WALL`): it cuts the wall by no more than that
     tolerance, as the sharp lap does. This is a defensive check: no input
     makes it fire (see "The wall check is defensive" below);
   - each tool disc on the blended lap lies in the material that the
     clearing (its cuts and its swept region) and the sharp lap clear
     (`BLEND_UNCLEARED`). The blend so takes no more than the sharp lap that
     the finish proved against the leave.
   - The radius must be finite, at least the tolerance and at most the tool
     radius (`BAD_BLEND_INPUT`).
   The two area checks allow the tolerance plus the flattening of a round
   of the geometry (`ARC_TOL`, 5 um): a fine blend arc may cross the chord
   of a round of the area by that much.
4. **V2 2D Contour asks for the blends** with `blend_turns`, at the radius
   of the old planner's door (`corner_arc_radius`: the blend radius, or the
   tool radius when none is set). Under In control and Wear the old
   planner's door refuses blends by name ("does not ride corner blends"), as
   before. The refusal "does not plan turning-point blends yet" is gone.
5. **The old planner does not change.** No file of the old planner is
   touched, and DEBUGGING V2 PATHS stays off by default; a V2 path stays
   held from the post. The operation stamp needs no new salt
   (`crates/app/src/operation/stamp.rs`): the v1 output of every contour is
   the same to the byte, and the V2 path is already stamped apart from it
   (#8181).

**Why.** The issue asks for a blend at each turning point with the same
parameters, inside the cleared material and off the wall, or a refusal by
name. The opening is the one construction that gives the tangent arc of a
line-to-line corner, of a corner next to a round and of a tight round, with
no corner detector over flattened arcs; the kernel already uses it for the
corner round of the boundary field (#4895 a3). Every case the opening
cannot read as one turn is refused, never cut.

**Considered and dropped.**
- *Blending only sharp vertices, as the old planner does* (`fillet.rs`,
  with `fillet_arc.rs` for a corner next to an arc). It needs a corner
  detector on the flattened region loops, where the chords of a small
  round turn as much as a corner. The opening needs none. So a round smaller
  than the radius is blended too; the old planner keeps it.
- *Keeping a corner sharp when its blend does not fit* (the old planner
  halves the radius up to four times, then keeps the corner sharp with a
  note). The issue asks for a refusal by name; a partly blended lap would
  be a silent change of the option.
- *Running the finish stage on the opened area.* Its lower bound would
  refuse each clearing cut that comes nearer to the blended corner than
  the leave. The blend leaves more stock at the corner, not less.

**Cost to change later.** The blend is one stage behind one recipe field.
Blending only sharp corners, or shrinking a radius that does not fit, is a
change of `turns` and `walk_on` in `finish/blend.rs`.

**The wall check is defensive.** `BLEND_CUTS_WALL` has no pin, because no
input of the stage makes it fire, and deleting it leaves the tests green.
Each point of a blended lap is a vertex of a loop of the opening, or the
start or the end of the sharp lap, which lie within `SNAP` (0.1 um) of that
loop. The opening and the room of the check are both built from the same
`area`, so a hand-built `Finish` or a wider `lap` region cannot move one
without the other. The opening lies in the area by construction. The
growing arcs are inscribed chords (`FLAT`, inside the arc). The shrink's
arcs at a reflex vertex of the area are inscribed too, so they can reach
past the area by at most their sagitta, which is under `ARC_TOL`. And the
reflex vertices of a cutter-centre area are the chords of its own rounds,
so each turns very little and its sagitta is far smaller. The room allows
the tolerance plus `ARC_TOL`, and the check ignores a run outside that is
shorter than `KERNEL_TOL`. A probe that was not committed (8 shapes:
square, rounded squares, T pocket, chamfer, island, triangle, star; 80
radii from 0.05 to 4) measured at most 1.4 nm of the opening past the area,
and 1920 recipe runs at tolerances of 1 nm, 0.1 um and the pins'
tolerance planned 1102 and never fired it. The check stays as the named
guard for a later change to the opening or to the room.

**Overlap with #8114.** PR #8114 (stock to leave, tabs and finish sequence
of the V2 Contour) changes the same files. A trial merge of the two heads
gives:
- textual conflicts in the `use crate::finish::{...}` line of
  `recipe_contour.rs` (not the fields), in two hunks of `contour_v2.rs`
  (the `tool_diameter` and `stock_to_leave` bindings of `supported()`, and
  the `level(...)` call next to #8114's `let tabbed`), in the case array of
  `planner_compare.rs` and in the rows of `docs/design/v2-parity.md`;
- one conflict that git cannot see: after the textual resolution the motion
  lib tests do not compile, `error[E0063]: missing field 'blend'` at #8114's
  new `crates/motion/src/machining2d/contour_v2_stock_tests.rs:241`. With
  `blend: None` added there, the merged tree compiles and passes.
- #8114's `tabs::fit_lap` re-fits `out.finish.laps`, which are the blended
  laps when a blend radius is set. Its lap area at the stock to leave is the
  area this stage opens.
- No test yet plans blends together with a stock to leave above 0 or with
  tabs. The second merge needs that pin; `blend: None` at #8114's recipe
  sites compiles, but does not decide what a blend means at the stock to
  leave or with tabs.
