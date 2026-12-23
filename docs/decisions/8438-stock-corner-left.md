# docs/decisions - 8438

## #8438 - A stock corner is the material that is left

**What was decided.** One reader, `app::stock_corner`, is what a stock
corner is measured from. A setup's own stock, and a carried stock that
nothing has cut (the positive-thickness box within 0.5 mm of the uncut
block on all six sides), stays `model::stock_world_aabb_for`. A setup
that takes what an earlier setup leaves, after a cut, is the axis-aligned
box of columns thicker than 1e-6 mm (`Body::positive_bounds`), in that
setup's frame. A column whose top meets its floor is not material.
`holding_bounds` is not used: it keeps that skin and the raw sides.

When the stock sim cannot say what is left, the refusal is the sim's own
words and the raw block is not used. An empty program ("no operations to
post") has cut nothing, so that one answer stays the raw block. The Work zero page, its footer, the
Setups box panel and the Issues card share one cache on `State`, keyed by
the document version, so a frame does not run the program sim. A stored
work zero off that material box is one Review row in Issues, with the
distance, and its fix opens the work-offset page.

The PR body uses `Agent: m3-grok · mkinney`. The 2026-12-14 grok cap asked
for a line `Agent: grok`. The kit line is the later rule for this agent,
and a second Agent line would be a second claim. This file records the
conflict. `Fleet-bug: yes` is on the PR.

**Why.** A faced top at Z18 was still read as the raw top Z20, so the next
face posted `Z-3.` instead of `Z-1.`. A contour that ends on the stock
bottom leaves a skin of no thickness, and that skin kept the raw corner
inside the incoming box. The operator touches the corner that is really
there. Measured on main `8384d13`, and still the bug at this branch's
base `535755d4`. The pinning test was not executed against that unmodified
tree: the reader was written before the test was registered.

**What was considered and dropped.**
- *Changing `stock_world_aabb_for` for every caller* - dropped. Callers
  that want the raw envelope (a setup's own stock, an uncut block) stay.
- *Using `holding_bounds`* - dropped. It widens side faces and keeps a
  zero-thickness skin, so a cut-away corner stays inside the box.
- *Comparing the volume to the box volume to detect "nothing cut"* -
  dropped. A cylinder's volume is not its box, and a hole in the middle
  does not move the outer corner.
- *Running the sim on every frame of the Work zero page* - dropped. The
  page, the footer and the Issues card read the cached box.

**What it would cost to change later.** The call sites are the Work zero
grid (`interact::anchor_reference`), `set_wcs`'s stock point, `OriginAt::StockBox`,
the Setups box panel, the origin words, a hole pattern's default top, and
the V-carve bottom guard. A different thickness cutoff is the `1e-6` mm
constant in `stock_corner`, and the "nothing cut" band is the `0.5` mm
constant beside it.
