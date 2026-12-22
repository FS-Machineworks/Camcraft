## #8085 - On a machine that posts a turn about X the short way, the posted walk takes the short way across the B seam

**Decided:** the fixture sweep (`posed_steel::sweep_on`) walks a posed
move on `midpose::short_letters` only when both of these hold:
- The mounted machine posts a turn of the part about X the short way
  (`Workholding::a_turn_short`). The app reads this from the machine
  that the op's setup mounts (`fixture::a_turn_short_of`), through the
  rotaries that a post script sees for it
  (`machine::tilt_chain::posts_a_turn_short`, then
  `cl::tilt_chain::posts_a_turn_short`). It is true for:
  - a lone A rotary along X or -X that is not stated to turn the tool;
  - the A/B pair nested A outer (`TiltNest::AOuter`, solved again by
    `Chain::solve`).

  It is false for everything else: the pair nested `Letters` or
  `Unstated`, a lone B, any machine with a C, and no machine.
- The move's turn is one that the rotary frame along X (or -X) makes:
  both poses lie in its plane (`posed_steel::a_rotary_turns`).

`short_letters` keeps the canonical letters, except that `b`'s B is moved
by whole turns to the value nearest `a`'s when the two are more than 180
apart. The end poses do not change. Every other move, and every other
caller of `midpose::intervals` (the solid, contact, rapid and mesh laws),
walks the canonical letters exactly as before.

**Why:** B is `atan2(ax, az)`. A pose under the axis (az < 0) with an x
of -0 reads B -180, and with +0 it reads B 180. A Rotary Guided pass with
a lateral shift writes both signs on the underside of the part. The
canonical lerp from one to the other runs through B 0, which is the tool
end over end. The sweep gave that interval a swing near pi and grew each
capsule by the stack's reach times the swing, so the machine-frame
verdict hit the Machine/Table box. On the issue's example project (shift
1 mm), a per-move probe in the fixed-box merge read a machine-frame `Hit`
on each move whose part-frame verdict was a hit (moves 10883 to 11235).
On move 10883 the interval's `am` was the negated pose and its `swing`
was 3.07 rad.

Whether the machine makes the long or the short turn depends on how its
chain is posted, not on the verify frame. The pre-review's chain probe
(`Chain::solve`, the B -180 then B 180 seam):
- On a `Letters` nest (an A table carrying a B table, or a head where B
  carries A) and on a lone B, it returns the letters as they come.
  fanuc.cps and doosan-dnm.cps (rtcp) write them as they come, so the B
  rotary turns the long way through B 0.
- On an `AOuter` pair it solves A -168 B 0, then A -167.9 B 0: the short
  way.
- A lone A along X is posted as a tool angle about X. tormach.cps,
  haas.cps and linuxcnc.cps unwrap it with `d - 360*round(d/360)`, the
  short way. grbl.cps, grblhal.cps and mach4.cps refuse an A that turns
  inside a section. fanuc.cps and doosan-dnm.cps refuse the B word by
  name.

The second version of this PR gated the short way on the verify frame
alone. On a `Letters` table-table machine the frame is along X, so the
long turn was hidden. The pins:
- `a_b_seam_under_a_turning_a_does_not_swing_the_stack_into_the_table`:
  the same move with `a_turn_short` false reads the table hit;
- `a_letters_table_table_pair_keeps_the_long_way` (post);
- `the_mounted_machine_states_whether_a_turn_about_x_posts_short` (app).

Two trunnions that do post the short way are left false, which is the
conservative side. They keep the canonical walk and can still flag a
false hit at the seam, as before this PR:
- the A/C trunnion that mach4.cps solves (`solveAcPose`);
- a Haas TR (A carrying B) through `post::trunnion_ik`.

This verify law cannot tell those posts from fanuc.cps on the same
machine.

Letters exactly 180 apart (B 0 to B 180, both in the A plane) keep the
canonical side. A half turn has no shorter way, and either lerp passes
B +-90, out of the A plane. The pin is
`a_half_turn_keeps_the_canonical_letters`. A and C need no rule: the
canonical A is an asin in [-90, 90], and the canonical C is always 0.

The issue's first reading (the pose leaves the A plane, so
`upright_turn` returns None) is not the cause. No flagged move was
`Unjudged`. On a probe cylinder with a helix guide, 0 of about 10,300
moves of a pass shifted by 0.5, 1 or -1 mm had a pose more than 1e-6
out of the A plane.

**Dropped:**
- The short way for every move (the first version). It hides a real
  long-way B swing on a head chain or a lone B rotary.
- The short way for every move under a rotary frame along X (the second
  version). It hides the same swing on a `Letters` table-table machine.
- Making the post unwrap B near the held B for those chains, so that the
  short way would be true everywhere. That changes posted G-code and is
  out of scope for a verify fix.
- Snapping a float-dust component to +0 before `axis_to_angles`. That
  repairs only an exact zero: poses with x of -1e-9 and +1e-9 still
  cross the seam (pinned).

**Cost to change:** one flag on `midpose::walk` (`intervals_short_way`),
one predicate in `posed_steel.rs`, one machine predicate in
`cl::tilt_chain`, and one `Workholding` field. If a post later unwraps B
on a `Letters` chain, the machine predicate can widen.
