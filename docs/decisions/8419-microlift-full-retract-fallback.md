## #8419 - A crossing microlift return falls back to a full retract

**What was decided.**

- `machining2d::microlift::link_at_retract`: when a LOW (non-high)
  return's profile fails the posting crossing check (`try_prof`), the
  operation is no longer refused with `MICROLIFT_REFUSAL`. That one
  return posts the full-retract shape instead - lift to the retract
  plane, rapid across to the lead, and the plunge back at feed onto
  the next pass's start - the same shape the planner's plain join (the
  3-D ladder's `None` join in `machining3d::hsm`) and the proved high
  return post.
- The retract plane (`hop_z`, the caller's retract-or-clearance plane:
  `machining3d::ladder` derives it as `retract_z.unwrap_or(clearance_z)`
  capped at `clearance_z`) carries the traverse. A low return's own
  scaled lift is no proved landing plane and never rides the traverse.
- The fallback is itself probed under the crossing law
  (`arc_cross::moves_cross_prior`, feeds against feeds): a fallback
  shape that still crosses keeps the named refusal. An unproved post
  is never emitted. On the 3-D paths (`retract_feed` unset) the
  fallback is a lift rapid, a traverse rapid and a feed plunge: the
  probe passes by the law's own shape; on the 2-D paths with a retract
  feed set, the lift's feed leg is really probed.
- Pins updated to the new behaviour: microlift Case 3 and the
  lift_swept crossing test (renamed
  `a_crossing_low_return_falls_back_to_a_full_retract`) pin the
  fallback - no refusal, the traverse on the retract plane, the feed
  plunge on the lead. The proved-high return stays allowed exactly as
  before (`a_rapid_landing_on_a_sub_cell_wall_strip_is_refused` keeps
  its shape: the high branch is untouched).

**Why.**

- Issue #8419: a 3D Pocket Adaptive with helix entry over a single
  rectangular island was refused - "entry refused: a crossing
  microlift has no proved rapid landing" after a partial path of 2579
  moves. The issue's expected result: "the generator falls back to a
  full retract for that one return instead of refusing the operation."
- The refusal was extra strictness over a convention the generator
  already runs: the joins the planner does not make microlift post the
  same full-retract shape on the same plane (the `None` join arm), and
  the level-to-level traverses ride the clearance plane. The
  planner's microlift choice is a speed choice, not a safety law; a
  return whose low profile cannot post now degrades to the plain
  join's shape instead of costing the operation.
- The red pin (`crates/app/tests/pocket3d_helix_island.rs`, from the
  issue's own reproduction: the same fixture, parameters and tool)
  failed at the baseline exactly at the reported refusal, with the
  same 2579-move partial path.

**What was considered and dropped.**

- An unconditional fallback with no probe: dropped - it could post a
  shape that still crosses an earlier feed. The probe keeps the
  "never emit an unproved post" promise (Prime Directive); the named
  refusal stays as the last resort.
- Riding the traverse on the low return's own scaled lift (the old
  comment's "axial fallback"): dropped - that plane is no proved
  landing plane; the lift_swept wall-strip fixture shows a low rapid
  landing over uncleared strip stock.
- Promoting the return to `high` at post time: dropped - the
  `LinkLaw::high` proof lives in the planner; flipping the flag in the
  microlift module would bypass it. The high branch keeps its
  proven shape untouched.
- Probing the high branch too: not done - its shape is planner-proved,
  and a new probe there could refuse cases that are green today.

**What it would cost to change later.**

- If a caller's retract plane can sit below part material (a
  user-set `retract_z` under an island top), the fallback traverse
  rides it - the same exposure every plain join and level traverse
  already carries. A future law could clamp the fallback traverse to
  a clearance-derived plane; the two updated pins and this file would
  change with it. `MICROLIFT_REFUSAL` stays live for a fallback that
  still crosses, so the refusal text and its `approach::refusal`
  entry need no change.