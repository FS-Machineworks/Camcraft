## #8810 - Bore stand-in and ring-to-ring traverses clear carried stock at the hop plane

**What was decided.**
- Added `ContourParams::carried_hop(plane)` returning `(entry_top + plunge_height.max(0.0)).min(clearance_z).max(plane)` whenever `entry_top > plane`, else `plane`.
- Used `carried_hop` for `engage_level` traverses (`contour_step`), `ring_dive` traverses (`contour_ring_link`), and `bore_entry` stand-in dives (`contour_bore`), with vertical lift to `tz` before horizontal traverse inside `substituted_dive_at` (`descent_dive`).
- On `Entry3D::Ramp` in `contour_bore`, skipped the straight-chord clearance exit (`!chord_clears`) when `!s.first && p.entry != Entry3D::Ramp` (`on_path_only`) so Ramp transitions after Helix/Plunge/Arc zig-zag along the already-cut path around islands instead of falling back to an axial dive.
- Split `helix_onto`, `orbit_crosses`, and `earlier_orbits` from `contour_bore.rs` into `contour_bore_helix.rs` along the helix-placement domain seam to keep `contour_bore.rs` under the 400-line limit.

**Why.**
- Carried stock from earlier operations can stand above `retract_z` (`material_top > retract_z`), causing horizontal rapids at `retract_z` in `engage_level`, `ring_dive`, and `substituted_dive_at` to cross through uncut carried stock. Raising the traverse plane to `carried_hop` (and lifting vertically first) clears carried stock up to `clearance_z` while leaving paths without carried stock above `plane` unchanged byte-for-byte.
- Skipping the straight-chord check on non-Ramp-entry lower levels allows `zig_segs_onto` to ramp along the cleared lead-in and ring around islands instead of forcing a stand-in dive, while keeping `entry: Entry3D::Ramp` straight-chord behavior intact.

**What was considered and dropped.**
- Raising all `Retract` traverses unconditionally to `entry_top + plunge_height` even when `entry_top <= retract_z`: dropped because `DEFAULT_PLUNGE_HEIGHT` (2 mm) would move `retract_z` planes on ordinary contours without carried stock.
- Removing the `chord_clears` check for all `Entry3D::Ramp` contours: dropped because explicit `Entry3D::Ramp` multi-bore contours rely on `"the ramp's chord is blocked"` when moving between disconnected bores.

**Cost to change later.**
- Localized to `ContourParams::carried_hop`, `contour_step`, `contour_ring_link`, `descent_dive`, and `contour_bore`. Any future per-operation stock-height traverse rule only needs to adjust `carried_hop`.
