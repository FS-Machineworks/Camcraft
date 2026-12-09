## #5793 - Swarf on a twisted ruled blade

**What was decided**

1. **The ruling of a saddle facet is an asymptotic direction.** Where the
   field analysis (`multiaxis/ruling.rs`) finds no developable ruling, and at
   least half of the curved, answered area is saddle ground (the two principal
   curvatures have opposite signs, and the smaller is at least a tenth of the
   larger), the region is read as a twisted ruled surface. Each saddle facet
   holds the direction of zero normal curvature (`multiaxis/twist.rs`). This
   branch runs only where `main` refused with "swarf found no ruling to
   follow". No program that generated before changes.
2. **Of the two asymptotic directions, the one that stands is taken.** A
   saddle has two. The pose takes the one with the larger `|z|`, pointed up:
   the straight line from the bottom edge of a blade to its top edge. On the
   blade of the issue the other line is level and turns with the height, and a
   tool on it lies across the blade, outside the 60 degree tilt cone of the
   report.
3. **A twisted region has no single pass direction, and none is refused for
   it.** The standing rulings are steep, so the flank is cut by the waterline
   rings of the swarf plan. The raster direction is the level direction that
   the saddles curve least along (it matters only on shallow ground). The
   refusals "the ruling runs along Z" and "the ruling turns across the region"
   apply to the developable branch only, as before.
4. **Every twisted pose is proved; the proof covers the whole flank column.**
   A flank on a twisted ruling is tangent at one point. Farther along the
   ruling it stands `r(1 - cos phi)` in the surface, where `phi` is the turn
   of the normal. The pose starts on the ruling and is lifted toward the
   contact normal through a fixed ladder (0, 0.25, 0.5, 1, 2, 3, 5, 7.5, 10
   degrees). The first step whose flank column is proved in air is the pose
   (`multiaxis/stamp_twist.rs`). The proof samples the column at a step `h`
   and a floor `m = r - tol/2` chosen so that `sqrt(m^2 - h^2/4) = r - tol`:
   then each point between two samples is proved, not only the samples.
   The first sample is at `h/2` (the "strict" sweep of
   `stamp_link::flank_floor`). With the ball centre itself at least `r - tol`
   from the part (the plan's tolerance), that sample proves the stretch
   `(0, h/2]` too: the squared distance from a point to the column is a
   parabola of unit curvature in `s`, and with `(h/2)^2 = m^2 - (r - tol)^2`
   its least value on `[0, h/2]` is at `s = 0`. The strict sweep fails closed
   where the 4096-sample cap cannot hold `h`, also when `h` is the half
   radius. (Added after the quick pass on PR #6023: without the lead sample a
   rim point stood 0.063 mm in the flank at `r = 3`, `tol = 0.05`, between
   the centre and the first sample.)
5. **No step proved means the program is refused by name.** The refusal names
   the move, the ball centre, the ruling and the tolerance. It does not fall
   back to the lean law for that station.
6. **The twist is reported in the notes of the path.** The note gives the mean
   rate the normal turns about the ruling (deg/mm) and the error a flank on the
   ruling would carry over the cut height.
7. **The ball cuts the flank.** The swarf plan of this kernel is a ball raster
   with rings, tangent to the model at the plan tolerance under each pose. The
   lift moves only the flank above the ball. The surface accuracy stays that
   of the ball path.
8. **Each pose of a twisted region answers to the column proof.** On a region
   that holds a twisted ruling, the poses that the twisted law does not state
   (the hold, the lean law's fallback and the facet-plane ruling, at a rim or
   cap edge, a level floor, or a rim facet whose ruled bit is cleared) are
   proved by the same column proof as item 4 (`stamp_twist::pose_clear`). A
   developable region keeps `flank_clear` unchanged, so no program that
   generated before changes. The exit rise (`stamp_rise`) keeps
   `flank_clear` as its precondition: its proof is the exact sweep of
   `stamp_sweep` that follows. (Added after the same quick pass.)

**Why**

- The issue asks for the ruling as the direction of zero normal curvature and
  for a report of the twist error. Items 1, 2 and 6 are that.
- Prime Directive: a flank on a non-developable ruling is in the surface by
  construction. Thus the pose is never taken as "surface truth" (the
  developable law does that). It is stated only with a proof, or refused.
- The half-radius step of the existing flank sweep (`stamp_link::flank_clear`)
  proves its samples only. With that step and a sample floor of `r - tol/2`,
  the independent sweep of the new test found a twisted pose 0.054 mm in the
  blade at a tolerance of 0.05 mm, between two samples at the blade rim. Item
  4 closes that for the new law, and item 8 for each other pose of a twisted
  region. The developable pose and the fallback laws of a developable region
  keep the old sweep: #6021 has the reading on `main` (a flank 0.076 mm in
  the mesh at a tolerance of 0.05 mm).
- Containment (item 1) keeps the change off each path that generates today:
  no golden output, catalog case or heavy lane can move.

**Considered and dropped**

- *The level asymptotic direction* (the tool lies along the blade, as on a
  developable tube). On the blade of the issue it is outside the tilt cone, it
  turns 30 degrees over the height and 90 degrees between the sides, and its
  flank error over a 60 mm blade is larger.
- *A straightness test* (walk the asymptotic line across the mesh and prove
  that it stays in the surface, so that a saddle that is not ruled is refused
  at the analysis). Dropped for cost: it needs a spatial index that the field
  analysis does not have. The flank proof guards the output instead: on a
  saddle that is not ruled the pose is lifted, or the program is refused at
  the stamp.
- *Twisted facets inside a developable region* (a part with a tube and a
  twisted blade). The developable branch is unchanged, so such a part keeps
  the behaviour of `main`. Follow-up issue #6022.
- *Fall back to the lean law where no lift is proved.* It gives more programs,
  but the pose then swings off the blade in the middle of a flank, and the
  fallback proof has the half-radius step.
- *A new flank-contact path (one pass of the flute along the ruling, with the
  error distributed between two rulings).* That is a new operation plan, not a
  fix of the ruling test. The swarf kind of this kernel finishes with the ball.
- *The tilt cone on the twisted pose.* The developable swarf pose does not
  apply `max_tilt_deg` (the ruling is the pose). The twisted pose keeps that
  behaviour. The machine limits check the posted angles.

**Limits (not exercised or not solved)**

- The reported STEP file was not run. The fixture is the same blade built in
  code as four bilinear patches with 1.5 mm to 2 mm facets. A STEP
  tessellation with long thin facets can read fewer facets as saddles.
- Readings on the blade of the issue at full size (60 x 6, 40 high, 30
  degrees, ball D6), one release run, each posed cut swept each 0.25 mm over
  80 mm of flank: at tolerance 0.05 mm, 12678 moves, deepest flank 0.0357 mm;
  at tolerance 0.01 mm, 34409 moves, deepest flank 0.0085 mm. 97 percent of
  the posed cuts lie within 18 degrees of the true ruling.
- A blade that twists fast relative to its chord reads partly as developable
  far from its striction line, and takes the developable branch as on `main`
  (seen at 150 degrees over 12 mm). Follow-up issue #6022.
- The 60 degree turn over 20 mm is refused: at the blade ends no lift of the
  ladder is proved.

**Cost to change later**

- The direction choice is one function (`twist::standing`), the ladder one
  constant (`stamp_twist::LIFTS_DEG`), the region test two constants
  (`ruling::TWIST_SHARE`, `twist::RATIO_SADDLE`). `ruling::Field` gained two
  public fields (`twist`, `twist_rate`); no code outside `ruling.rs` builds a
  `Field`.
- A change of the proof step moves the lift of each twisted pose, and with it
  the posted angles of twisted programs only.
