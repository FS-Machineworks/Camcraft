## #5811 - 2D Contour on open centre-line chains: the app marks the source open, and crossing law (a) stands down

**Decided (unattended, #5811):**
- A new field `open_centerline: bool` on `VerifyContext` (`camcraft-sim`), default `false`. When it is `true`, crossing law (a) (the Feed-Feed XY crossing check in `sim::verify::crossing`) returns no warnings. The other gouge laws still run.
- The app sets `open_centerline = true` only where every source chain of the 2D Contour is an open drawn run. The sketch route sets it when the plan has no region loops and at least one item. The selection route sets it when the selection has no closed loops and at least one open run. The contour_open route and the tilt arm keep `false`.
- The default is `false`, so every existing verdict is byte-identical. Only an open centre-line Contour changes.
- Safety holds. `section::judged(Mode::Boundary)` is true, so gouge laws (b) and (b2) and the stock check still run on an open centre-line Contour. Only the crossing law stands down.

**Why:** a 2D Contour on open centre-line chains (for example a figure-8) cuts a path that crosses itself by design. Crossing law (a) reads each Feed-Feed XY crossing as a fault and blocks the post. The verify input carries no chain or source information: `VerifyContext` has no open/closed flag, and a `Move` has no chain membership. So verify cannot tell an open centre-line run from a closed contour on its own. The app knows the source is open centre-lines, so the app must tell verify. This follows the plunge_stepdown discipline (#864): a new field, default off, that only the app sets where it is true.

**Dropped:**
- A full stand-down of `Mode::Boundary`. This would also silence real crossings in closed contour operations, where a crossing is a real fault.
- Downgrading `Crossing` to a non-blocking warning. This would change `blocks_post` for every mode and let a real crossing through silently, against the Prime Directive.
- Threading chain or source information into `Toolpath` or `Move`. Too invasive for the signal needed; one `VerifyContext` flag is the smallest change.

**Cost to change later:** low. One field and one stand-down condition; removing them restores the old behaviour. The pinning tests (`crossing_open_centerline`) pin both directions: an open centre-line crossing is not a hold, and the same crossing under a plain boundary still reports.

## #7858 review addendum - a known gap: the selection route stands law (a) down for sided runs (2026-12-21)

**Recorded (unattended, from the counted review of #7858 / PR #8024, SHOULD-FIX at `generate.rs:761`):**
- The sketch route carries the #7858 fix: its setter requires every item to be an unsided drawn centre-line (`p.items.iter().all(|i| i.open_side.is_none())`), so a sided sketch keeps law (a) in force. The selection route keeps the original #5811 rule: `open_centerline = loops.is_empty() && !runs.is_empty()`, with no sided guard.
- The reported case (a contributor report the reviewer could not reproduce, read only): stock 70x70x10 with a corner notch, two notch walls picked as runs, Side Outside, D10. The run planners use `contour_open_run_sided` with the op side when the part is not solid, so a picked run with Side Outside is an offset ride beside a wall - the same case #7858 removes from the sketch route - yet law (a) stands down and the crossing feeds raise no `Crossing`.
- This is old behaviour of #5811, not a regression of #7858; the review did not make it a blocker of that PR.

**Decided (unattended):** keep the selection-route rule as it is and open a follow-up issue (#8043) to reproduce the reported case and, if it reproduces, apply the same stand-down rule to the selection route (a side other than a plain centre-line ride turns the stand-down off).

**Why:** the reviewer could not reproduce the case, and changing the stand-down of a live feature (#5811) on an unreproduced report risks breaking the unset centre-line selection route, which pins the stand-down in both directions today. A reproduction first is the cheaper and safer order.

**Dropped:** applying the sided guard to the selection route in the #7858 fix without a reproduction.

**Cost to change later:** low. One condition at the selection-route setter; the follow-up issue names the reproduction that decides it.

## #7858 review fix - old caches of sided sketches read Stale once (2026-12-22)

**Decided (unattended, SHOULD-FIX of the counted review at `2ade5966`):** a 2D Contour with a Left or Right chain row writes the scoped salt `sided-sketch-crossing-7858` beside the #4717 side-room salt in `contour_sketch_pick::stamp_authored_direction`. A cache made under the old stand-down reads Stale once and its post waits for a regenerate.

**Why:** the verify verdict for the same input changes (sided chains whose leads cross are now held), and the post gate trusts the warnings a cache carries. The scope is the same as the #4717 salt: only operations with a sided row change their stamp.

**Dropped:** a bump of `GENERATOR_OUTPUT_VERSION`: it stales every cache of every kind, and `stamp.rs` is over 400 lines.
