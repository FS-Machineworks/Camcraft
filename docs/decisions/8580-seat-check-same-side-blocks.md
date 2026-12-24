## #8580 - Require opposing mod vise blocks for a grip

**What was decided:** Added `jaws_oppose` in `crates/app/src/seat_check_other.rs` (checking that at least two blocks have world-XY clamping directions with `dot < -0.5`). Both `seat_check_alone::a_pair_grips` and `seat_check_other::mod_vise` now require an opposing pair before treating blocks as a grip or offering "Part hangs here".

**Why:** Two fixed blocks touching the stock from the same side are stops, not a grip; counting them allowed a parked vise to become a spare and allowed the setup to post with nothing gripping the part.

**Considered and dropped:**
- Requiring `JawSide::Fixed` + `JawSide::Adjustable` metadata only: checking world-XY facing direction directly handles rotated blocks, multiple pairs on a plate, and both OD and ID clamping.
- Requiring `(b.pos - a.pos) · dir_a > 0`: dropped so outward-facing ID clamping remains valid.

**Cost to change:** Low; `jaws_oppose` is the single helper called by both checks.
