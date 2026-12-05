## #5641 - Read proven remaining stock for the 2D depth ladder

**What was decided:** For whole-model 2D Contour and 2D Pocket, read the
regional stock top left by earlier operations when actual stock facets and
a readable, finite prior-stock grid provide that height. Use the lower of
the regional raw-stock maximum and the regional prior-stock maximum. Apply
this reading only to upright operations with analytic declared stock.

Whole-model Contour first reads a conservative cover of all actual stock
facets through the existing stock-cover API, before planning any band. It
then refines the reading over the union of every generated band's reach.
Pocket reads its known cutting region. DXF, open-boundary and picked
Contour forms keep their existing behavior.

Keep the operation's declared Top as the anchor of its depth ladder. Keep
feature-floor passes: a floor may legitimately be closer than one stepdown
to another level. The material-top entry protection and final safety checks
remain in force.

**Why:** The baseline synthetic Face-to-Contour sequence cuts at Z46, Z36,
Z35, Z34, Z22, Z10 and Z0 after facing raw stock from Z47 to Z46. The raw
stock height preserves an air pass at Z46 and adds Z35 alongside the ladder
anchored at Z46. Z36 is the feature floor and remains valid. A proven
remaining-stock height lets the ladder distinguish removed stock from
material that still stands above Top, without moving the requested Top.

The reading stays conservative. Unknown or unreadable prior stock, partial
removal that leaves higher material in the relevant region, and unsupported
tilted frames retain the existing stock reading. Real stock above Top keeps
the first-level and approach protections. This decision does not suppress
the reported Pocket warning; its existing stock reading still determines
whether to show it.

**Considered and dropped:** Replacing the raw stock top globally would let
clearance proved in one region change an operation elsewhere. Suppressing
the warning without a stock proof would conceal material the approach still
has to clear. Removing every pair of levels closer than one stepdown would
also remove necessary feature-floor passes. Changing 3D Pocket generation
is outside this bounded 2D fix.

**Cost to change later:** Extending the reading to more contour forms,
tilted frames or other operation families needs a conservative coverage
proof for their full cutting region and tests for both removed and remaining
stock. No project-file change is required for this derived generation value.
