## #8062 - A closed solid whose outlines nearly touch is sectioned by its mesh edges

**What was decided.** The slicer joins chord ends by position, on a key of
1e-6 mm. When that key says "non-manifold", and `closed_solids` proves the
mesh to be closed outward solids, a solid that the key refuses on its own is
now chained by the mesh edges that it crosses (`slice_by_edge.rs`). The
region is built from the outlines as the facets wind them, and its area must
agree with the area that the winding gives, to within the rounding of the
outline. Each other refusal stays: an open mesh, mixed or inward winding, a
cavity shell beside the contact, solids welded along a shared edge, and a
shell that overlaps itself, with the one exception below.

The proof welds corners up to 1e-4 mm apart. That weld only says which facets
share an edge. The points of the outline come from each facet's own corners,
as on the way by position. The refusal stays where the weld takes a corner
over the plane, and where the two facets of an edge put its point more than
1e-4 mm apart.

**Why.**
- The mesh is sound. Two steep blocks on a flat floor whose feet share a
  corner have outlines that part by `dz * run / rise`. The pocket reads the
  floor at 1e-6, 2e-6 and 3e-6 mm over it, where the outlines of the
  issue's relief are 1e-7 to 3e-7 mm apart. Both points round to one key,
  four chords meet there, and all three probes fail.
- On a closed mesh that uses each edge once each way, each crossed edge ends
  one chord and starts one chord. No distance is part of that, so no wall is
  too steep for it.
- The way by position runs first, as before. Only a section that was refused
  can change. A caller that tries again at a second plane (`material_above`,
  1e-6 mm higher) now keeps the section of its first plane where that one was
  refused before.
- The winding, not the nesting, says which side is material. A pit behind a
  knife-edge ridge has corners on the plate's own outline, and a nesting
  count can then read the pit as a second plate.

**What it accepts that was refused before.** A closed shell that touches
itself along a line without a shared mesh edge now sections as the two parts
that touch. That is its exact section, and two separate solids in that
contact already sectioned as their union (#1407). A wall thinner than the
1e-6 mm grid vanishes from the section, as it does on the way by position.

**What the area check does not catch.** The check compares two sums. In a
shell built for it, an overlap (counted twice) can be made up for exactly by
an inside-out part (counted as negative). Such a shell is sectioned, with
both parts as material. That is also what the way by position gives for the
same shell at a height where no outlines nearly touch, so it is no new kind
of answer.

**Considered and dropped.**
- Split a point with four chords by the direction of the chords. It pairs by
  angle, a wrong pair is a wrong island, and it needs the same proof first.
- More probes, higher over the floor (1e-5, 1e-4, 1e-3 mm). The diff is
  smaller, but a wall that is steep enough still fails, an island lower than
  the probe is lost, and callers that slice at their own plane keep the
  fault.
- Take the outline from the welded corners. A corner that the weld moves over
  the plane gives a wrong outline: with a needle's tip 5e-5 mm over a floor
  corner, 186.79 mm2 for 115.48. A test pins it, and one pins its mirror
  under a top face.
- A finer key. It moves every section that works today, and a steeper wall
  still fails.

**Not changed.** A cavity shell in the same mesh as a near contact keeps the
refusal, because `closed_solids` takes outward shells only. The text of the
refusal is unchanged: it now reaches only a mesh that is not proved sound.

**Cost in time.** A plane that needs this takes about twice as long as its
refusal did: 21.5 s for 10.2 s on 1,965,600 facets, 0.9 to 1.0 s for 0.4 to
0.6 s on 161,600 (debug build, busy machine). A job that stopped at its first
refused level now pays it at each such level.

**Cost to change later.** Low. One call in `slice_bodies::union_section`;
without it each such section is refused again.
