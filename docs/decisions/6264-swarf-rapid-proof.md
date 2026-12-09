## #6264 - Swarf proves each rapid under a lean for its whole move

**Decided.**

1. The swept flank guard of #6232 (`stamp_between::guard_between`) now
   judges rapids too. A rapid that leans at either end is proved by a
   rapid model of its own (`stamp_rapid::rapid_proved`), not by the
   tip-linear model of a cut. The first rapid that is not proved refuses
   the path by name ("swarf rapid between its move ends at move N ..."),
   with the path as the refusal's ghost. An upright rapid (upright at both
   ends) is not judged here, as before.
2. The rapid model: a posed rapid posts under tool-tip control (the posts
   refuse a tilted move without it, `fanuc.cps` `tilt`), so the control
   moves the tip on the programmed axes X, Y, Z of the part frame. Each
   axis runs monotone from its start to its end. A straight G0 and each
   dogleg order are such paths, so the tip stays in the axis-aligned box
   of the two move ends. No machine setting says if G0 is straight or a
   dogleg, so the model covers both.
3. A held pose (a turn under 1e-6 rad): the union of the flute columns of
   all tips in the box is a zonotope (the box plus the column segment).
   The proof is exact, not sampled: a facet vertex in the zonotope fails,
   and the exact triangle-triangle distance of `stamp_sweep` reads the 24
   parallelograms that hold its boundary (6 box faces at each end of the
   segment, 12 box edges swept along it). The floor is `r - tol` (less
   the 0.1 micron slack of #6232), the floor of a cut: a rapid that leaves
   a contact starts at the cut's own tolerance. A residual turn under
   1e-6 rad adds its lever to the floor.
4. A pose turn: the axis path between two poses depends on the machine's
   rotary axes, which the plan does not know. A turn is proved only above
   the part: both poses point up (`a_z >= 0`), and the lowest tip of the
   box stands the floor over the top of the part. The argument: a tilt
   axis that runs monotone between two tilts of 90 deg or less tilts no
   further between them, so each column point stands over its tip. Any
   other turn is not proved, and the path refuses by name.
5. The link law (`stamp_link::link_swings`) keeps its swing where it
   stands when the rapid model proves it there (with the floor at the
   full radius `r`). Otherwise the link rises straight up under the
   outgoing pose until the lower tip stands on the clearance plane,
   swings there, and comes straight down under the incoming pose, then
   plunges as before (`stamp_rapid::swing_rise`). A straight rise or
   descent under a held pose moves one axis, so the guard proves it
   exactly; the swing above the part is proved by the turn rule. Where
   the rise does not help (the clearance plane under the part's top, or
   a column that meets the part on the way up), the guard refuses by
   name. Without the rise, the guard refused the blade of the app and of
   `swarf_pose_continuity` at its first link swing (turn 83.7 deg at
   tip z 9.5, under the blade's top at 12).
6. `multiaxis::rapid_in_air` is public: the pinning test reads the guard
   on each rapid of the open tube.
7. Pinning tests:
   - `swarf_rapids::every_rapid_under_a_lean_on_the_open_tube_is_in_air_or_refused_by_name`:
     an independent reader (the column of each tip on the straight line
     and on the six dogleg orders, against the tube's exact distance)
     finds 82 of 720 rapids under a lean in the wall (the plan's own
     rapids past the tube's ends). The guard proves none of them, and
     swarf refuses the tube by name. The guard proves each of the 181
     link swings past 30 deg, each above the tube with both poses up.
   - `swarf_rapids::the_rapid_past_the_tube_end_under_a_lying_pose_is_not_proved`:
     the rapid of the finding.
   - `stamp_rapid` unit tests: a rapid that is clear on its straight line
     but in on a dogleg is not proved; a retract along the normal and a
     single-axis move at the contact height are proved; a facet wholly
     inside the swept columns is caught; turns are proved only above the
     part with both poses up; bad input fails closed; the guard refuses by
     name.
8. The blade posts and verifies clean as before (the app's
   `swarf_generates_blade_lying_axes_and_verifies_clean` and
   `advanced_swarf_adds_the_coarse_rungs`, their full-band twins, and
   `swarf_pose_continuity` with its link ratchets). The five-axis
   catalog example keeps its path: its swings stand over the part and
   are proved where they stand.

**Why.** On the open tube a rapid under the pose [1 0 0] passed the tube
end with its column through the wall, and the link swings turned the
pose beside the part. No law proved either. The Prime Directive puts a
refusal before an unproved move.

**Not covered.** A control without tool-tip control that runs a dogleg
in its own machine frame under a turned table: its tip path leaves the
part-frame box. The posts' joint mode owns that case (the kinematics
are known there).

**Considered and dropped.**

- The ball on the diameter of the two ends (Thales) as the tip's set:
  it covers a dogleg in any frame, but it also refuses each exit rise
  straight up a flank (the ball dips into the flank by half the rise).
  Built and measured: it refused the blade at its first exit rise. A
  single-axis move under tool-tip control is straight, so the box is the
  model.
- The tip-linear model of #6232 for rapids: it does not cover a dogleg.
- Proving a swing beside the part under one kinematic family (a tilt
  axis and a rotary about Z, short way round): the post can take the
  long way round for a rotary limit, so the model is not safe.
- Refusing each link swing beside the part, with no rise: built and
  measured, it refused the blade of the app, its guide project and the
  pose-continuity fixtures - a working swarf program that the rise
  proves.
- A rise on every link: it would move the five-axis catalog example's
  path, whose swings the model proves where they stand.
