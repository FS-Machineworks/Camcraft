## #8868 - Count the pre-screen work instead of the wall clock

**What was decided.** The test `production_2d_auto_engages_thin_wall_and_stiffness_and_prescreens_fast` no longer measures wall-clock time. It counts the work the pre-screen did: the decline must come from the vertex-budget gate, and the note must carry the counted work (the part vertices and the budget limit). `MAX_PART_VERTS` becomes `pub(super)` so the test pins the real constant.

**Why.** The 500 ms wall-clock limit failed on a busy runner (620 ms) with no code change in `crates/motion` (#8868, post-merge run 51717079838 on `79118c27e4`). Wall-clock time depends on runner load; the work the pre-screen does does not. The vertex-budget gate sits before feature detection, rasterization and every planner stage, so "declined at this gate, with the counted vertices in the note" is the load-free form of "the pre-screen stayed cheap". The ORDER (coor 169459, 2026-12-25) prescribed counting work instead of the clock and forbade raising the limit.

**Considered and dropped.**
- Best of 3 measurements: dropped by the ORDER - it loosens the check a little.
- Raising the 500 ms limit: forbidden by the ORDER, and it keeps the load dependence.
- A work counter threaded through `ThinOutcome` (new variant or a stats struct): it touches every `Declined` match site, which is not one small PR. The decline note already reports the counted vertices and the limit.

**Cost to change later.** If a later gate must also be work-bounded, the same check extends to that gate's note. A counter inside `ThinOutcome` would then be the cleaner route.