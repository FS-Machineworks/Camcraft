## #8220 - A helix reads its depth where it meets another feed

**Decided.** The crossing law (a) of the verifier (`camcraft-sim`
`verify::crossing`) reads the depth of an XY arc's chord at the XY meeting
point, as #7122 does for two straight descents. A helix is linear in Z
over its sweep, and each chord carries its own Z ends
(`Move::segments3`, the helix law of the stock engines). The depth at a
chord's parameter `t` is the Z at `t` of the chord's span: `Move::chords`
steps the radius and the angle together, so the arc point within the
sagitta of chord point `t` is the one at `t`. (For a circle that is about
the point at the chord point's angle; for a spiral it is not, by up to
the chord's own drop.) Two feeds whose Z bands overlap cross only where
their depths there are within `DESCENT_DEPTH_TOL` (5e-3 mm) plus a
sagitta margin. Planar pairs keep the one-plane rule. Near-parallel pairs, vertical-plane (XZ, YZ) arcs and a
chord that turns a quarter or more keep the whole-band rule. Two straight
moves read exactly as before (the margin is zero for them).

The margin: each true curve lies within `sa` of its chord (the circle's
sagitta, or for a radius-ramp arc the larger bound `arc_chords` chords
it by, `hypot(r, 2 |dr / dtheta|) * phi^2 / 8`). Where the curves meet
under this chord pair at about the chords' angle, they meet within
`(sa + sb) / sin` of the chords' meeting point, `sin` about the sine of
the curves' angle there (below). Along each feed the depth changes by at most its slope
times that reach plus its own sagitta (for an arc, the slope per mm of
chord times pi / 2, the most arc length per chord length up to a half
turn). The law adds both; the own-sagitta term is slack in every fuzz
case (no true meeting needs it) and is kept as cover. At the default
chord tolerance the margin is a few microns. Each curve's direction lies within half its chord's turn of
the chord's, so `sin` is taken as the chords' sine less
`sin((phi_a + phi_b) / 2)`, about a floor on the curves' own sine. Where
that is not positive the chords' angle says nothing of the curves' (they
may be near tangent) and the pair keeps the whole-band rule.

**What the law does not guarantee.** `(sa + sb) / sin` is an estimate,
not a bound: it holds only for a meeting under the chord pair being read,
at an angle near the chords'. Law (a) reads each crossing chord pair
alone, so a true meeting at one depth that lies under no properly
crossing chord pair is not seen. Main misses such a lone meeting too;
where the move pair meets again apart, main held the pair by the band of
that other chord pair, and this law passes it. That happens for two arcs
nearer tangent than their chords resolve, and for a meeting a fraction of
a chord from a move's end. The production chord tolerances are the
verifier's `GOUGE_TOL` 0.01, `ARC_FIT_TOL` 0.01 (pocket, trochoid,
adaptive), the Circular helix reading's 0.01 and 0.001, and microlift
and entry 0.01. Fuzzed against the true curves (true meetings at one
depth that main flags and this law passes; gen/verifier joint-snap
artifacts that main also shows left out):
- 30,000 broad cases: 0 at those tolerances (2 at 0.1 and 0.4).
- 6,000 + 6,000 spiral-vs-line cases: 0.
- 20,000 near-tangent circle pairs aimed at one depth: 4 at 0.01, 3 at
  0.005 and 1 at 0.001, about 1 in 1,400 of the set's true meetings
  that main flags. Each is a meeting within 1.3% of a move's end (end
  fraction 0.001 to 0.013) whose pair meets again apart.

The law never flags a pair that main does not. Of main's 5,324 false
refusals in the broad fuzz (pairs apart in truth), 2,712 are fixed and
2,612 stay flagged; taking the reach over the reduced sine keeps 214 of
them that a reach over the chords' own sine fixed. Whether the residual is
acceptable is the maintainer's call; the alternative is to keep the band
for every arc pair whose chords turn more than their crossing angle
resolves, or to read the move pair as a whole.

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
- Read a spiral chord's depth at its point's angle about the centre (the
  first version). Right for a circle to within the sagitta, but a
  spiral's chord point runs off that angle by up to the chord's drop:
  396 of 6,000 hard spiral cases were read apart at one depth (pinned by
  `a_spiral_chord_reads_its_depth_at_its_own_parameter`).
- Keep the band only where the chords' sine is at most
  `sin((phi_a + phi_b) / 2)`, and take the reach over the chords' own
  sine (the second version). It fixed 214 more false refusals in the
  broad fuzz but missed a near-tangent meeting at tolerance 0.01 (pinned
  by `a_reach_over_the_curves_own_sine_keeps_a_near_tangent_meeting`).
- Keep the band wherever the chords' sine is at most
  `sin(phi_a + phi_b)`. It holds the pyramid's offset rings again.
- Give radius-ramp arcs the band. Simpler, but it would hold spiral
  pairs that pass apart in truth; the `arc_chords` bound keeps them read.

**Cost to change later.** Low: one function and its enum in
`crates/sim/src/verify/crossing_meet.rs` and the chord list of
`crates/sim/src/verify/crossing.rs`. The bucketed law and its all-pairs
reference share the predicate, so they cannot disagree.
