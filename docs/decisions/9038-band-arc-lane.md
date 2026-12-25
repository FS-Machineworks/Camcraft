## #9038 - The Arc transition of a later depth band reads if its lane is open

- **What was decided**: A 2D Contour ring that starts in a later depth band has no record of the arcs of the bands above. `wall_arc_to` now reads the posted cuts (`contour_arc_lane.rs`). The lane is open where the tool center already stood over each point of the arc, at most one stepdown higher. If the lane is not open, the arc is stepped down from the top of the stock, one stepdown at a time, as #8267 does inside one band. The two emitters use the same function.
- **Why**: The first level of a ring in a band was read as "nothing stands over this arc". That is correct for the first band only. In the second band the ring can have entered by a Plunge above, so nothing had cut the lane, and the arc cut 9.5 mm at a stepdown of 5 mm.
- **Considered and dropped**:
  1. Step down in each later band without a check - it adds arcs in air to each job whose lane is open.
  2. Keep the record of the opened arcs for the whole path - it changes the two emitters, which #8961 and #9037 change now, and the ring numbers of two bands do not agree.
  3. Count a lane that several other cuts opened together - it needs the area proof of `contour_avoid_stock.rs`, which reads a sloped cut at its higher end, so an arc never proves its own lane. The cost of this choice is an extra pass there, never a deep one.
  4. Refuse the job by name - it can be cut safely.
- **Not changed**: the first band with carried stock over Top Z. Its first level keeps its path.
- **Cost to change later**: one module, and the salt `stamp_9038`, which makes each saved 2D Contour with the transition Arc on the wall side read Stale one time. The parameters do not say if a plan has two bands.
