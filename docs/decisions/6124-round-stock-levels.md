## #6124 - a thin stock margin: rough every level, or refuse by name

**What was decided.**

1. *The rule.* The 3D Pocket ladder now tracks whether a level meets the
   model: the level's target is smaller than the footprint. When every
   level that meets the model is too narrow for the tool and only the
   levels above the model cut, the path carries a second note,
   `NO_LEVEL_ON_MODEL` ("3D Pocket cut no level beside the model ...").
   On a whole-model 3D Pocket or Multi-Axis Rough whose stock stands
   beside the silhouette, the app refuses on that note by name:
   `open_side::uncut_beside`. The refusal is a `GenError::Invalid` with
   the moves as a ghost, so the op reads Failed in the Issues card and
   never ok.
2. *The footprint.* A cutter centre stands `r + leave` inside the
   footprint and `r + leave` off the part. So the footprint must reach
   `2 (r + leave)` (+ 0.1 mm) past the silhouette for a level beside the
   wall to cut. `open_side::wall_reach` grows the whole-model footprint to
   that reach only in these cases:
   - the footprint does not reach that far already (more than 1e-3 mm²
     is missing), and
   - stock stands outside the silhouette (more than 0.05 mm beside it).

   The growth is cut to the reach of that stock, and the setup's other
   parts stay out (the `keep_out` of `open_sides`). Where the margin is
   at least about r, and where the stock is the part's own footprint, the
   function returns the footprint unchanged. Those outputs stay
   byte-identical.
3. *Cache.* The stamp gets a scoped salt `wall-reach-6124` for the 3D
   Pocket and Multi-Axis Rough kinds. Their caches read Stale once, and
   the committed examples that hold a 3D Pocket are restamped (stamp
   lines only). `GENERATOR_OUTPUT_VERSION` is not bumped, so the stamp of
   no other kind moves.

**Why.**
- The Prime Directive: a result that leaves the stock beside the part
  standing at every real level must not read ok.
- A refusal in the ladder alone was wrong. The ladder does not know the
  stock: a part whose stock is its own footprint (`pocket3d_air_band`) has
  nothing beside it, and the levels above it are the real cut. So the
  ladder names the fact, and the app, which knows the stock outline,
  decides.
- The widened ring stays out of the part: the level law subtracts the
  part at each level, and the centre is eroded by `r + leave`. It stays
  out of the other parts through `keep_out`. Like the existing band
  (which already lets the disc reach r past the stock), the ring runs in
  the air past the stock. A fixture there is judged by the post gate's
  fixture law on every move. The Adaptive air band refusal judges it
  first where it applies.

**Considered and dropped.**
- A global `GENERATOR_OUTPUT_VERSION` bump: every kind's caches would go
  Stale, and every committed example would need a restamp, for a change
  to two kinds.
- Widening the footprint of every whole-model op to `2r`: wide-margin
  outputs would change, with churn but no fix.
- Refusing for a picked or controlled region: its footprint is the user's
  boundary, and the app cannot tell whether stock stands beside the model
  there. The note still names the case.

**Adaptive.** The air band (`2r + leave` past the stock) already reaches.
On the round repro the HSM plan is refused or over load at every level,
and it falls back to Offset rings, which now cut the skin to the bottom.
No Adaptive test is committed: one run of the round part takes about
10 minutes in debug. The readings are in the PR.

**Cost to change later.** These can change in one place each:
- the refusal text and condition: `uncut_beside` and `stock_beside`;
- the reach law: `wall_reach`;
- the scoped salt.

**Restamp.** The 3D Pockets of `examples/catalog/3d/rest` (two) and
`examples/catalog/3d/rough-finish` (one) are restamped: stamp lines only,
the values read from the branch's `op_stamp` after they were checked
fresh on `origin/main`. `examples/guide-3d.camproj` is left as it is: both
its ops already read Stale on `origin/main` (stored stamps unequal to the
main stamps), so a restamp here would mark a cache fresh that this PR
did not prove.
