## #8267 - Pre-step an unopened 2D Contour Arc transition lane instead of refusing or dropping the arc

- **What was decided**: When a lower level of a 2D Contour enters by `Entry3D::Arc` (`wall_arc_to` on the wall side, `bore_arc_entry` on the bore side) and the prior level at that `e2` did not cut the arc lane (for example because the first level entered by `Plunge`, `Ramp` or `Helix`, or because `e2` moved on an avoid contour), pre-step the arc lane from the standing stock top (`entry_top` or the last cleared arc depth) down to `z_top` in increments of at most `stepdown` before descending from `z_top` to `z`.
- **Why**: The user explicitly asked for an `Arc` transition. Stepping the arc lane down in `<= stepdown` passes keeps every move at most one stepdown deep, preserves the requested `Arc` transition, leaves existing `entry: Arc` paths unchanged, and keeps non-centre-cutting plunge refusals intact.
- **Considered and dropped**:
  1. Refusing `entry != Arc` combined with `transition == Arc` — rejects valid setups that only needed the arc lane opened once.
  2. Falling back to an axial `Plunge` (`graze`) on the transition — silently ignores the user's `Arc` transition on every level.
- **Cost to change later**: Localized to `contour_entry.rs` (`wall_arc_to`, `bore_arc_entry`, `arc_pre_steps`) and the per-ring `last_arc` tracker in `contour.rs` / `contour_avoid_emit.rs`.
