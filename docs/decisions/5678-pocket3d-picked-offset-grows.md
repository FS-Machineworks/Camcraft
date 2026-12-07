## #5678 - 3D Pocket: a positive Boundary offset grows the picked faces' footprint

**What was decided.** On a 3D Pocket with picked faces, a positive Boundary
offset now grows the footprint of the picks. Three limits apply:

1. The rule runs only where the positive offset is the one region control
   (`AreaControls::grows_selection`): no containment, no extension, no
   extra boundary, no open boundary. The corner style is used for the
   growth. `outer_offset` is ignored, because a closed area ignores it.
2. The grown footprint stays inside the region that the area controls give
   (the silhouette under the same offset). Thus it is never more than the
   clearing of the same operation with no picks and the same offset. The
   material of the other parts of the setup that stands above the picked
   floor is taken out of it.
3. The open-edge law (#5181) stays on in that case. It runs on the footprint
   as picked, as with no offset, and the result is united with the grown
   footprint. Thus a small offset never gives less than no offset.

**Why.** The help text says that the offset grows "the selection's area".
Before, `keep_region` cut the area down to the footprint as picked, and each
Boundary edit switched the open-edge law off. A picked open ledge with +7
was refused "too narrow", although it generated with no offset.

**Safety.** The level law of the 3D Pocket sections the picked model at each
plane, so a wall holds the cutter a radius off as before
(`a_positive_offset_on_a_walled_pocket_cuts_no_wall`, and the `wall_gap`
reading of the ledge tests). Where the grown footprint passes the end of a
wall, the cutter goes round that end at a radius, as the plain area law does
for an operation with no picks.

**Considered and dropped.**

- Grow the footprint for each Boundary edit that has a positive offset
  (with a containment, an extension or an extra boundary). Dropped: with
  those controls the user gives the boundary, and their old result stays
  byte for byte. A user report can open this again.
- Run the open-edge law on the grown footprint. Dropped: the centre would
  pass the grown edge by half a radius more than the offset says.
- A negative offset that shrinks the picked footprint. Not in this issue:
  the old result stays (the offset shrinks the silhouette only).
- Growth under a tilted tool axis. No 3D Pocket has a tilted plane today;
  under one the footprint stays as picked.

**Cost to change later.** The rule is one method (`grows_selection`), one
function (`open_edge::grown_by_offset`) and one union in the 3D Pocket arm
of `generate.rs`. A wider rule changes the method only.
