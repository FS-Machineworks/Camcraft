## #8537 - 2D Contour bore-side Arc entry: step down from the opened arc

**What was decided.** For a centre-cutting tool on the bore side (`bore_arc_entry`),
lower-level and pre-stepped `Entry3D::Arc` descents step down from the opened (or
first pre-stepped) arc's top plane by each level increment, reusing its start point,
radius, direction, and sweep cap (`bore_arc_step_sequence`). A scoped `#3704` cache
salt (`contour-bore-arc-level-step-8537`) is added in `stamp_8267.rs` for
`OpParams::Contour` with `side != Side::Outside` and `links.arm(entry) == Entry3D::Arc`.

**Why.** Lower levels previously started from `mat_top + plunge_height` (`Z 1.0`),
hitting the `90 deg` sweep cap (`start = Y -9.0`, `top = Z -2.0`) instead of matching
Level 1 (`start = Y -9.084`, `top = Z 1.0`, `80.406 deg`). That mismatched curve
produced a `4.175 mm` axial engagement reading on the `0.25 mm` grid against a `4 mm`
stepdown, emitted a redundant Level 1 pre-step, and plunged outside Level 1's cleared
footprint.

**What was considered and dropped.**
- Returning `true` from `column_opened` for `Entry3D::Arc`: Level 1 passes its arc
  start at `mat_top + plunge_height` (above stock), so rapiding to `prev_z + plunge_height`
  at the arc start would crash a rapid into uncut stock.
- Changing non-centre-cutting behaviour: non-centre-cutting tools cannot plunge below
  `mat_top`, so their `Arc` descents stay unchanged.
- Adding a new `stamp_*` module in `crates/app/src/operation/mod.rs`: colocated in
  `stamp_8267.rs` (same pattern as `#8250` in `stamp_6548.rs`) to avoid unnecessary
  merge conflicts on `mod.rs`.

**Cost to change later.** Low. Confined to `bore_arc_entry` in
`crates/motion/src/machining2d/contour_entry_arc.rs` and the salt predicate in
`crates/app/src/operation/stamp_8267.rs`.
