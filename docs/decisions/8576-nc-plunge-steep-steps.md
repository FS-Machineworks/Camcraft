## #8576 - Track cumulative descent and lateral travel across tiny steep feed steps

**Decided:** Add `steep_down`, `steep_lateral`, and `steep_surface` to `PlungeChain` (`crates/sim/src/verify/nc_plunge.rs`) to accumulate consecutive descending linear feeds whose slope is steeper than `RAMP_LIMIT_DEG` (excluding full straight plunges with `down > tol && straight(m, tol)`, which reset the steep run). `read_steep_surface` snapshots the stock top under the tiny-step run before the individual steps cut it away, so `0.009 mm` steps do not mask a 9 mm descent against the flushed grid. In `nc_spindle.rs`, when a non-centre-cutting tool hits `chain.step(m, tol)` and `chain.cum_steep(tol)` holds (cumulative descent `> tol`, cumulative lateral travel `> tol.max(STRAIGHT * steep_down)`, and `< STEEP * steep_down`), call `chain.steep(...)` so it emits `Warning::PlungeNotJudged` once for the run.

**Why:** Previously `steep(m, tol)` required each single move to have `down > tol && !straight(m, tol)`. Splitting a 37° feed into 1000 steps of `(X +0.012, Z -0.009)` passed `down <= 0.02` and `lateral <= 0.02` on every step, resetting the straight-hole chain every 3 moves with zero findings.

**Cost / Change later:** Two `f64` fields on `PlungeChain` and one branch in `nc_spindle.rs`.
