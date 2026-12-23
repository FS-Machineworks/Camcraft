## #8398 - 2D Contour, Inside, Ramp entry: no straight ramp across the uncut core

**What was decided.** The straight chord of the bore side's Ramp arm
(`contour_bore::bore_entry`, `Entry3D::Ramp`) now has one more proof,
`chord_within_step`: at each point of the chord, read at a pitch of one
hundredth of the tool diameter, the stock over the tool tip is at most the
level's own step (`mat_top - z`). The stock top at a point is the one the
plunge arm already reads (`column_top`, #2301): the plane above where the
level's path (lead-in and ring) or an earlier plunge opened the column,
else the top of the cut (carried stock included). Where the chord fails
the proof, the arm takes the zig-zag ramp along the lead-in and the ring
that it already takes for a chord that is too steep; where that does not
fit either, the existing stand-ins hold (the fed stand-in of
`start_plane::lifted_or_fed`, then the named substituted dive).

**Why.** With an overlap that ends in a pocket corner, the level above
ends far from the next lead-in. A thin last level (0.5 mm under the level
above) passed the angle test of the straight chord, and the chord ran
straight across the core of the pocket. The bore side cuts only its ring,
so that core still stood at Top Z: the feed cut 12.4 mm deep with a 4 mm
stepdown, and no check named it. The chord test (`chord_clears`) reads only
the room beside the finished wall, never the stock above the chord.

**Effect on other paths.** The proof is always true on the first level
(the material top is the chord's own top) and on a column that no level
opened (`fresh`: the top of the cut is the material top). It changes only
a lower level's straight chord that leaves the cut path. Such a chord
always met the core at full height, so each changed program had a feed
deeper than one step; the zig-zag replaces it on the path the level cuts
anyway.

**Speed.** The chord is read at a hundred points per tool diameter, and
`column_top` scans the whole path and every move at each point: on a large
fine ring (an inside round pocket r150, D1, 40 levels) that was ten times
main's generation time. `contour_bore_chord::ChordColumn` gives the same
value at each read (bit for bit; a unit pin and a probe compare them): it
takes the plunges and the path segments near the chord once per chord, and
files the segments in bins along the chord, so a read tests only the few
segments near it. A read outside the chord's box takes `column_top`
itself. With it the r150 case is back at main's time.

**Considered and dropped.**
- A height model of the stock under the chord: exact, but a stock model per
  level in the generator; the path test is what the plunge arm already
  trusts, and it errs on the safe side (a chord through a column that a
  move other than the path opened zig-zags instead).
- Refuse the level: the zig-zag ramp is a legal, proved motion that the arm
  already posts for a steep chord.
- Lift and start the chord over the top of the cut: a 3 degree ramp from
  Top Z down 12.5 mm needs a run of about 240 mm, which no pocket of this
  kind has; it would zig-zag anyway.

**Cost to change later.** Local: one function and one call in the Ramp
arm. A stock-model proof can replace `chord_within_step` without a change
to its caller.
