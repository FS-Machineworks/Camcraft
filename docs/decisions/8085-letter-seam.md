## #8085 - The posed walk takes the short way across the B seam

**Decided:** `midpose::walk` lerps the canonical letters of the two
poses after `b`'s B and C are moved by whole turns to the value nearest
`a`'s (`midpose::letters`). The end poses do not change: B and C are
angles mod 360. The walk's rate, its swing bound and each interval pose
come from the same letters, so the bound holds for the path that it
walks (`the_swing_bound_holds_between_the_samples`,
`the_cos_a_weighted_bound_holds_near_the_pole`).

Letters 180 or less apart keep their canonical values. A half turn has
no shorter way, and the canonical side is the one the laws pin:
`reach_laws::radial_rapids::the_over_the_end_face_detour_is_clean_and_a_low_one_blocks`
indexes +X (B 90) to -X (B -90) over the top through B 0. A plain
"nearest" rounding (`round(-0.5)` = -1) moved B to 270 and swung that
rapid down through B 180 into the bar, and the test went red.

**Why:** B is `atan2(ax, az)`. A pose under the axis (az < 0) with an x
of -0 reads B -180, and with +0 it reads B 180. A Rotary Guided pass with
a lateral shift writes both signs on the underside of the part. The long
way from -180 to 180 lerps through B 0, which is the tool end over end.
Thus the posed sweep gave the interval a swing near pi, grew each capsule
by the stack's reach times that swing, and the machine-frame verdict hit
the Machine/Table box. On the example project of the issue (shift 1 mm),
a per-move probe in the fixed-box merge read a machine-frame `Hit` on
each move whose part-frame verdict was a hit (moves 10883 to 11235). On move 10883 the interval's `am` was the negated pose and its
`swing` 3.07 rad. The issue's first reading
(the pose leaves the A plane, `upright_turn` returns None) is not the
cause. No flagged move was `Unjudged`, and on a probe cylinder with a
helix guide, 0 of about 10,300 moves of a pass shifted by 0.5, 1 or -1 mm
had a pose more than 1e-6 out of the A plane.

**Dropped:**
- Snap a float-dust component to +0 before `axis_to_angles`. That repairs
  only an exact zero; two poses with x of -1e-11 and +1e-11 still cross
  the seam the long way.
- Change `letter_rate`. Its other caller, the posed gouge read
  (`posed_gouge.rs`), lerps its own letters without this rule. A smaller
  rate there would understate its bound. `letter_rate` is unchanged.

**Cost to change:** one helper in `midpose.rs`. The posed gouge read and
`rotary.rs` keep their own letters. If they need the same rule, they can
call `midpose::letters`.
