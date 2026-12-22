## #8085 - Under an A rotary, the posed walk takes the short way across the B seam

**Decided:** the fixture sweep (`posed_steel::sweep`) walks a posed move
on `midpose::short_letters` only when the machine makes the move's turn
with an A rotary along X: a rotary frame is stated, its axis is parallel
to X, and both poses lie in its plane (`posed_steel::a_rotary_turns`).
`short_letters` keeps the canonical letters, except that `b`'s B is moved
by whole turns to the value nearest `a`'s when the two are more than 180
apart. The end poses do not change. Every other move, and every other
caller of `midpose::intervals` (the solid, contact, rapid and mesh laws),
walks the canonical letters exactly as before.

**Why:** B is `atan2(ax, az)`. A pose under the axis (az < 0) with an x
of -0 reads B -180, and with +0 it reads B 180. A Rotary Guided pass with
a lateral shift writes both signs on the underside of the part. The
canonical lerp from one to the other runs through B 0, which is the tool
end over end. The sweep gave that interval a swing near pi, grew each
capsule by the stack's reach times the swing, and the machine-frame
verdict hit the Machine/Table box. On the example project of the issue
(shift 1 mm), a per-move probe in the fixed-box merge read a
machine-frame `Hit` on each move whose part-frame verdict was a hit
(moves 10883 to 11235). On move 10883 the interval's `am` was the
negated pose and its `swing` 3.07 rad.

On an A rotary along X, the motion between two such poses is a small
turn about X. The 4-axis posts write that turn as an angle about X and
take the short way, so the short-way walk is the motion the machine
makes. That is not true everywhere. On a head chain where B carries A,
and on a machine with a lone B rotary, `cl::tilt_chain::Chain::solve`
gives B as it comes, and fanuc.cps and doosan-dnm.cps post it as it
comes. There, B -179.95 then B 179.95 turns the long way through B 0. The
first version of this PR took the short way for every move and missed
that swing (pre-review probe: steel over the tip of a head read clear).
The pin `a_b_seam_without_an_a_rotary_keeps_the_long_way_and_is_struck`
keeps it judged.

Letters 180 or less apart keep their canonical values. A half turn has
no shorter way, and the canonical side is the one the laws pin:
`reach_laws::radial_rapids::the_over_the_end_face_detour_is_clean_and_a_low_one_blocks`
indexes +X (B 90) to -X (B -90) over the top through B 0.

A and C need no rule. The canonical A is an asin in [-90, 90], and the
canonical C is always 0.

The issue's first reading (the pose leaves the A plane, `upright_turn`
returns None) is not the cause. No flagged move was `Unjudged`, and on a
probe cylinder with a helix guide, 0 of about 10,300 moves of a pass
shifted by 0.5, 1 or -1 mm had a pose more than 1e-6 out of the A plane.

**Dropped:**
- The short way for every move (the first head of this PR). It hides a
  real long-way B swing on a head chain or a lone B rotary.
- Making the post unwrap B near the held B for those chains, so that the
  short way would be true everywhere. That changes posted G-code, and it
  is out of the scope of a verify fix.
- Snapping a float-dust component to +0 before `axis_to_angles`. That
  repairs only an exact zero; two poses with x of -1e-11 and +1e-11 still
  cross the seam.

**Cost to change:** one flag on `midpose::walk`
(`intervals_short_way`) and one predicate in `posed_steel.rs`. If a post
later unwraps B, the predicate can widen to that machine.
