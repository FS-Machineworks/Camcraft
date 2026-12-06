## #5680 - A 3D Pocket link beside a wall an earlier operation left stock on feeds through that stock, and verify convicts a rapid through it

**What was decided.** An operation's "skin law" holds when the operations
ahead in the setup left more stock on the walls than this 3D Pocket keeps
(the largest `stock_to_leave` of the cutting operations ahead, against its
own). Under that law:

- **Generator.** Each vertical rapid of the 3D Pocket path (pass-end lift,
  level link, exit, or a drop) is read against the part. If part material
  within `tool radius + leave ahead` of the axis stands above the rapid's
  lower end and above the operation's Top, the cutter's edge is in that
  skin. The rapid becomes a feed at the plunge feed up to 1 mm above the
  skin, then a rapid for the rest of the way. The end points and the line
  stay the same. The skin's top is the part top plus the leave ahead, or
  the rest grid's highest column within that reach, whichever is higher.
  The path carries a note that says so.
- **Verify.** The same law runs after the other rapid laws. A vertical
  rapid that runs through the skin is convicted as `rapid_in_stock`
  (`Warning::RapidInStock`), which blocks the post. No prior-grid
  acquittal runs after it.

**Why.**
- The rest grid's cell is an eighth of the smallest tool radius ahead
  (3.125 mm for the issue's D50). It cannot hold a 0.3 mm or a 2 mm skin,
  so the law reads the part's exact facets: the skin is within the leave
  of the part.
- Taking the operation's Top as the floor keeps every path whose Top is
  at or above the wall top byte for byte. That operation's own upper
  levels cleared the skin as they rode the wall.
- A feed through the skin is what the shop does when it cannot step off.
  It keeps the move on the same line, so no new collision or crossing can
  appear.

**Considered and dropped.**
- Stepping off the wall sideways before the lift. This needs a free
  direction at every pass end, which is a new linking algorithm for each
  strategy, and the step itself could cross the skin.
- Reading the skin from the rest grid alone. It is too coarse, as the
  numbers above show.
- A new warning variant. `rapid_in_stock` already names the fault and
  already blocks the post on every surface (the post refusal, MCP, UI).
- Applying the law to other operation kinds. Their Top is not a level
  ladder's Top. A contour or finish that rides the wall removes the skin
  as it goes, so the same floor would convict good paths. This stays
  limited to the 3D Pocket.

**Known limits.**
- The leave ahead is the largest one in the program ahead. If a later
  operation ahead already removed that skin, the link is fed where a
  rapid would have been safe. This is slower, never unsafe.
- An upper level of this operation that skipped a stretch of wall (a tool
  that did not fit there) is not modelled. Such a stretch below the Top is
  read as cleared.
- A posed (tilted) operation reads no prior, so the law does not run for
  it.

**Cost to change later.** Small. One function each in
`camcraft-motion::machining3d::skin_lift` and
`camcraft-sim::verify::prior_leave`, plus two calls in the 3D Pocket arm
and the verify block of `generate.rs`.
