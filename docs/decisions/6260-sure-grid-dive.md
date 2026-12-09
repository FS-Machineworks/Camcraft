## #6260 - Verify's dive, plunge and undercut re-reads read the sure prior grid

**Decided:** The re-reads of a convicted dive (`acquit_by_prior`), feed plunge (`acquit_plunge_by_prior`) and undercut (`acquit_undercut_by_prior`) read the sure grid of the program ahead (`PriorCell::sure`, #6224), not the centre-sampled grid (`PriorCell::get`). The two call blocks move out of `generate.rs` into `operation/prior_reread.rs` (`acquit_dives`, `acquit_undercut`), so that a unit test reads the same grid choice that generation makes. Without a sure grid, the convictions stand. The undercut re-read now cuts the prior only when an undercut law convicted, as the dive re-read already did.

**Why:** A ridge 0.36 mm wide stands between two lowered centres of a 0.375 mm grid. The centre grid reads it as cut, so a dive, a plunge or an undercut head into it was acquitted in silence (Prime Directive). The sure grid keeps each column at or over the stock of its whole cell, so it can only keep a conviction that the centre grid dropped, never drop one that it kept.

**Considered and dropped:**
- A test only at `camcraft-sim` level, with the two grids passed to the sim functions. It shows the gap, but it cannot see which grid `generate.rs` passes: a revert of the call to `get` would stay green.
- Falling back to the centre grid when no sure grid exists (a carried plan, a held stock that is not on the column engine). That brings back the gap for exactly those plans.
- Switching `verify_bodies_with_prior` (the joined-bodies read, `generate.rs`) too. The issue does not name it, and it reads the prior for a different law. It stays on the centre grid and is named as a follow-up.

**Costs:**
- A carried plan (one that crosses setups) has no sure grid. Its dive, plunge and undercut convictions now stand, where the centre grid acquitted some of them.
- A dive or plunge next to a wall cut by the program ahead now needs about 0.36 mm more clearance (at a 0.375 mm cell) before it is acquitted.
- A tool ahead with a radius under `cell * 0.96` cuts nothing in the sure grid, so a dive into its cut stands.

**Cost to change later:** A tighter sure grid changes `stock_sim::sure_op` only. The grid choice of these re-reads is in one module, `operation/prior_reread.rs`.
