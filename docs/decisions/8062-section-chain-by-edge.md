## #8062 - A closed solid whose outlines nearly touch is sectioned by its mesh edges

**What was decided.** The slicer joins chord ends by position, on a key of
1e-6 mm. When that key says "non-manifold", and `closed_solids` proves the
mesh to be closed outward solids, a solid that the key refuses on its own is
now chained by the mesh edges that it crosses (`slice_by_edge.rs`). The
region is built from the outlines as the facets wind them, and its area must
agree with the area that the winding gives, to within the rounding of the
outline. Each other refusal stays: an open mesh, mixed or inward winding, a
cavity shell beside the contact, solids welded along a shared edge, a shell
that overlaps itself.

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

**Considered and dropped.**
- Split a point with four chords by the direction of the chords. It pairs by
  angle, a wrong pair is a wrong island, and it needs the same proof first.
- More probes, higher over the floor (1e-5, 1e-4, 1e-3 mm). The diff is
  smaller, but a wall that is steep enough still fails, an island lower than
  the probe is lost, and callers that slice at their own plane keep the
  fault.
- A finer key. It moves every section that works today, and a steeper wall
  still fails.

**Not changed.** A cavity shell in the same mesh as a near contact keeps the
refusal, because `closed_solids` takes outward shells only. The text of the
refusal is unchanged: it now reaches only a mesh that is not proved sound.

**Cost to change later.** Low. One call in `slice_bodies::union_section`;
without it each such section is refused again.
