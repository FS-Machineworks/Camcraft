## #8444 - 2D Contour bore-side Plunge transition checks room and link clearance before diving in the core

**What was decided.** On a lower level of a `Side::Inside` 2D Contour (`!s.first && prev_z < p.clearance_z`) with `Entry3D::Plunge`, `contour_step::bore_plunge` checks whether earlier cuts opened `dive_room(center, 0.0)` down to `prev_z` and either left it on `e2`, do not link straight across to `e2`, or already cut the `room -> e2` link down to `prev_z` (`plunge_room_open`). When true (for example, when the first level also entered with `Entry3D::Plunge`), it keeps diving in the room under M8.2 A. When false (for example, when the first level entered with `Ramp`, `Helix`, or `Arc` along the ring and left the interior core uncut), it dives at the lead-in/ring start `e2` instead, using `contour_peck::dive` bounded by `contour_peck::disc_floor` at `e2` so each axial step stays within one stepdown and no feed crosses uncut core.

**Why.** Diving in `dive_room` when `Entry` was `Ramp`/`Helix`/`Arc` and `Lead` was `None` plunged through uncut core (up to carried stock + stepdown, e.g. 7 mm on a 2 mm stepdown) and then fed full-width across that uncut core back to `e2` with no warning.

**Considered and dropped.**
- Always diving at `e2` for `Entry3D::Plunge`: violates M8.2 A (`contour_inside_shrinks_and_flips_travel`, `contour_bore_wall_pick_defaults_inside`, `contour_inside_forces_inside_on_boss`), which requires `Entry3D::Plunge` with `Lead::None` to enter through the bounded room rather than dwelling on the finished wall.
- Stepping the entire core down level by level in `dive_room`: adds unrequested core-clearing plunges and cross-core links on every level after a `Ramp`/`Helix`/`Arc` entry, when `e2` is already cleared at `prev_z` by the ring above.

**Cost to change later.** Self-contained inside `contour_step::bore_plunge` and `contour_step::plunge_room_open`; switching to an area-clearing strategy or full stock-aware core check later touches only those two functions.
