## #6190 - A ball or bull-nose rapid down into its corner band beside a low wall

**What was decided.** In the skin law (`LeaveLaw::cleared_to`,
`crates/sim/src/verify/prior_leave.rs`) the cleared run of a vertical rapid
now starts at its low point `lo`, not one corner radius over it. The band
`lo .. lo + corner` counts as cleared only through a feed near the same XY
(within `FEED_NEAR`) whose lowest height there is at `lo` or below: that
band then starts at `lo` and runs up one flute length over the feed's
highest height there, as before. A feed whose tip stayed above `lo` keeps
its old band (one corner radius over its lowest height up). The rule is
the same for a rapid up and a rapid down. The generator
(`feed_through_skin`) and verify (`convict_rapids_through_leave`) read the
same `skin_top`, so the one change makes the generator plunge-feed such a
rapid and makes verify convict a rapid that stays.

**Why.** The old start `lo + corner` read the rapid's own corner band as
cleared because the full radius only begins there. But the rapid itself is
what sweeps through stock: a ball of radius 5 whose tip stops at Z8 is
4.9 mm wide at Z12, so it drags through a skin 2 mm from its axis that
stands to Z12 (the issue's probe). Nothing of the operation had cut there.
A feed whose tip went at least as low at the same XY had a corner at least
as wide at each height of the band (same tool, same axis, a lower tip), so
everything the rapid's corner reaches, that feed already cut. This is why
a feed at `lo` or below still clears the band and the lift after a pass at
its own height keeps its old reading.

**Considered and dropped.**
- Bound the corner band by the true corner reach (the corner profile
  `r(h)` against the distance of the part at each height). More exact, but
  it needs the part's distance per height inside the disc and a corner
  profile in `camcraft-sim` (none exists there), and it is a new algorithm
  for an `effort:high` fix. The chosen rule is on the safe side of it: it
  can call a skin that the corner would just miss a hit, which costs a
  plunge feed, never a gouge.
- Change only downward rapids. An upward rapid with no feed at its foot has
  the same geometry; treating both alike is simpler and stricter. A lift
  right after a pass at its own height reads as before.

**Existing pins.** None changed. `a_bull_nose_clears_the_full_radius_only_over_its_corner`
and the other `prior_leave` and `skin_lift` pins stay green: their lifts
start where a feed at the same height ended.

**Cost to change later.** One function (`cleared_to`) and its pins. A
finer corner-reach law can replace the start rule without a change to the
callers.
