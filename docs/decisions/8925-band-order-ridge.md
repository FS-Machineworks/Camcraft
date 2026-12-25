## #8925 - A contour remembers the ridges of its vertical lead-ins across depth bands

- **What was decided**: The path keeps a record of the ridges that its vertical lead-ins leave (`contour_ridge.rs`). The record goes from ring to ring, from level to level and from band to band. On the wall side, a lead-in that comes nearer than one tool diameter to a ridge of a level above is entered by a dive that stops at the lead-in height. It is not entered by the flat link from ring to ring. If the job asks for an Arc, Ramp or Helix there, that entry stands down, and an `entry:` note names it. The record gives the height at which that dive stops, because #8367 gives the height up above a level that is entered by an Arc, a Ramp or a Helix. The two emitters (`contour.rs` and `contour_avoid_emit.rs`) use the one record.
- **Why**: A dive that stops at the height leaves a ridge under the lead-in. The emitter read from the schedule of one band only if a ring is the first or a later ring of a level. In a whole-model job the second band can cut the rings in a different order. The ring that was first is then second, and its flat link and lead-in cut the ridge and a full stepdown in one move (7.054 mm at a stepdown of 5 mm).
- **Considered and dropped**:
  1. Keep the ring order of the band above - the order also serves the travel and the tabs, and a new ring has no place in the old order.
  2. Stop each ring-to-ring dive at the height - it changes each contour with two rings and a height, also those that are correct now.
  3. Refuse the job by name - it can be cut safely.
- **Cost to change later**: one module, and the salt `stamp_8925`, which makes each saved 2D Contour with a lead-in height read Stale one time. The parameters do not say if a plan has two bands.
