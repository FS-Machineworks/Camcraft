## #8220 - A helix reads its depth where it meets another feed

**Decided.** The crossing law (a) of the verifier (`camcraft-sim`
`verify::crossing`) reads the depth of an XY arc's chord at the XY meeting
point, as #7122 does for two straight descents. The depth is the arc's Z
at the meeting point's angle about the arc's centre: a helix is linear in
Z over its sweep, and each chord carries its own Z ends
(`Move::segments3`, the helix law of the stock engines). Two feeds whose
Z bands overlap cross only where their depths there are within
`DESCENT_DEPTH_TOL` (5e-3 mm) plus a sagitta margin. Planar pairs keep the
one-plane rule. Near-parallel pairs, vertical-plane (XZ, YZ) arcs and a
chord that turns a quarter or more keep the whole-band rule. Two straight
moves read exactly as before (the margin is zero for them).

The margin: each true curve lies within `sa` of its chord (the circle's
sagitta, or for a radius-ramp arc the larger bound `arc_chords` chords
it by, `hypot(r, 2 |dr / dtheta|) * phi^2 / 8`). Where the curves meet
under this chord pair at about the chords' angle, they meet within
`(sa + sb) / sin` of the chords' meeting point, `sin` the sine of the
chords' angle. Along each feed the depth changes by at most its slope
times that reach plus its own sagitta (for an arc, the slope per mm of
chord times pi / 2, the most arc length per chord length up to a half
turn). The law adds both. At the default chord tolerance the margin is a
few microns. Chords that cross no steeper than half their joint turn
(`sin <= sin((phi_a + phi_b) / 2)`) keep the whole-band rule: there the
chords' angle says nothing of the curves' own, which may be near
tangent.

**What the law does not guarantee.** `(sa + sb) / sin` is an estimate,
not a bound: it holds only for a meeting under the chord pair being read,
at an angle near the chords'. Law (a) reads each crossing chord pair
alone, so a true meeting at one depth that lies under no properly
crossing chord pair is not seen, and the move pair passes where main
held it by the band of another of their chord pairs. That happens for
two arcs nearer tangent than their chords resolve, and for a meeting a
fraction of a chord from a move's end. In a 30,000-case fuzz against the
true curves, after the band rule above, 1 case at the production chord
tolerance 0.01 remains (two circles near tangent, true sine 0.029,
meeting at dz -0.001, case 15654 of the review fuzz) and 8
more at tolerances 0.05 to 1.0. The law never flags a pair that main
does not. Whether this residual is acceptable is the maintainer's call;
the alternative is to keep the band for every arc pair whose chords turn
more than their crossing angle resolves, or to read the move pair as a
whole.

**Why.** A single 3D Pocket with `rest_rough` and a helix entry on a plain
pyramid was held by 19 (offset rings) or 22 (zigzag) crossings. Each pair
was an entry helix of the coarse leg against one of the rest leg; where
they meet in XY they are 0.04 to 1.4 mm apart in Z, so nothing is cut
twice at one depth. #7334 had left arcs on the band rule because
`Move::chords` does not say where each chord lies along the move;
`Move::segments3` does (the same chords, with Z at each joint), so the
reason no longer holds. The generators' entry checks share the predicate
(`crossed_pairs`), so they also stop refusing such helices.

**Dropped.**
- Hand the coarse leg's moves to the rest leg's entry checks (the other
  fix the issue names). It changes the shared ladder, and the verdict on
  other paths of the same shape (two helices stacked at different depths)
  would stay wrong.
- Depth linear along each chord with no margin. With a coarse chord
  tolerance the chords' meeting point lies off the true one, and a true
  meeting at one depth can read as apart (pinned by
  `a_coarse_helix_chord_keeps_a_margin_for_its_sagitta`).
- A wider fixed tolerance for arcs. It would hide true crossings of steep
  helices and still hold the 0.04 mm pairs.
- Key the spiral margin off `ARC_RADIUS_NOISE` (circle or not). Lattice-
  snapped centres already put every generator arc past 1e-10 relative,
  so the test says nothing; the bound is taken for every arc chord and
  is the circle's sagitta when the end radii agree.
- Give radius-ramp arcs the band. Simpler, but it would hold spiral
  pairs that pass apart in truth; the `arc_chords` bound keeps them read.

**Cost to change later.** Low: one function and its enum in
`crates/sim/src/verify/crossing_meet.rs` and the chord list of
`crates/sim/src/verify/crossing.rs`. The bucketed law and its all-pairs
reference share the predicate, so they cannot disagree.
