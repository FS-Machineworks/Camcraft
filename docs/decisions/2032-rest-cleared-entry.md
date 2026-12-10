## #2032 - Prove the full cutter on a 2D rest entry

**What was decided:** A 2D rest pass that still has cleared stock plunges
only where the whole cutter disc, inset by the rest margin, lies in stock
the previous cut proved clear, then feeds in a straight line into the rest
pass. The line stays in the pocket's legal cutter-center area, so a wall
or an island blocks it. The nearest such point to each pass is the plunge.
A clear tool axis is not accepted. Unknown, missing, and stale stock stay
occupied, and a cut depth no floor proves is refused by name. No entry
hole is assumed.

The entered previous tool's opening is that proof at every depth of this
operation: the tool is still trusted to have cut the pocket to the same
floor. Previous-operations rest reads the proved floors, one depth at a
time, and refuses an unreadable grid before it cuts. When the previous
tool fits nowhere, or no earlier operation cut, the whole pocket is still
cut by the ordinary pocket entry. That path is not a cleared-space entry
and is not changed.

**Why:** PR #1817 measured corner plunges whose axis stood on cleared
floor while the rim met the cusp. Issue #1490 is that gouge. The rest
rings (#1816) stay as they are; only the plunge that starts them moves.

**Considered and dropped:** Reusing the adaptive rest entry module would
couple waterline rest to a planner it does not run. Treating `cleared_links`
as the entry would change pass links, not the plunge. Prepending the
cleared point onto every ring of a corner would put the cutting leg back
over cleared floor, which #1816 removed. A plunge anywhere the axis is
clear leaves the rim in the cusp.

**Cost to change:** The plunge point is the nearest proved center, not a
search over curved approaches. A closed ring rotates its seam so that
feed cuts neither the ring nor a neighbour. A pass that does not start
in proved clear stock and has no such feed is refused by name, with its
start point: keeping its own dive would plunge with no proof (review of
PR #6024). The pocket is also refused by name when no cleared room exists
at all (missing, stale, unproved, or smaller than the cutter). Dropped:
keeping that dive, and narrowing the PR to part of #2032. The ladder certifies a cleared plunge against the legal
centers, widened by the dive's wall margin, so a plunge on that
boundary is accepted. The plunge stays inside the legal centers. The
approach is posted as a straight feed, because folding it into the
ring's arc fit bows that arc across the ring. A feed shorter than the
rest reach and outside that reach is not posted: it would be a
cleared-floor lap (#1816). It is posted after all when the pass start
is not itself proved clear, because a dive there could meet the rest
material by up to that short distance. A helix or a ramp needs a radius of floor
the cleared band beside a corner ring does not have, and swinging one
there cuts the wall, so those entries keep the rest center's own dive.
Replacing the straight feed with a path inside the clear region would
be a new planner.
