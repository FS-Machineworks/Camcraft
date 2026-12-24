## #8610 - Raise 3D Pocket descent tops to standing rest/mask stock height

**What was decided:** Added `level_ctx::rest_standing_top(lvl, xy, base)` returning the highest finite stock column under the tool disc (`r + 0.5 * cell`) in `lvl.rest` (never below `base`, capped at `base.max(lvl.p.material_top())`). Applied it in `descent::mat_top`, `descent::feed_down`, and `descent_retry::rapid_to_descent`.

**Why:** On `rest_rough: true` after an earlier rough (where `lvl.field` is `None`), `mat_top` returned the previous level's plane `pz` blindly, and `rapid_to_descent` used `prior_plane` blindly. When an upper level skipped an inside corner (e.g. thin rest stock or an earlier adaptive rough leaving material standing up to `Top Z`), the next level rapided straight through standing stock (causing blocking `RapidInStock` warnings).

**Considered and dropped:**
- Raising `top` unconditionally to `material_top()` whenever `lvl.rest.is_some()`: would add unnecessary vertical feed moves over already-cleared regions.
- Checking only `r` without the `0.5 * cell` margin: a stock cell whose edge touches the cutter rim could still trigger `RapidInStock`.

**Cost to change:** Low; `rest_standing_top` is a pure helper returning `base` unchanged when `lvl.rest` is `None`.
