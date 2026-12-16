## #5556 - Pallet change between setups in the LinuxCNC post (M60)

Date: 2026-12-16

**Decided:**
- Add `pallet_changer: bool` (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) to `Machine` in `crates/post/src/machine/def.rs`, parsed from `.mch` (`general.pallet_changer` or top-level `pallet_changer`), mirrored in `machine_installation::mirror`, and exposed to post scripts as `machine.palletChanger`.
- In `assets/posts/linuxcnc.cps`, read `PARAM Pallet` in `onParameter`. Between sections on different pallets (after `onSectionEnd` / `endPreamble` has stopped the spindle with `M5` and coolant with `M9`), if `machine.palletChanger` is true and `retractMethod` is not `"none"`, call `liftZ()` and write `M60` (LinuxCNC pallet shuttle and program stop); otherwise refuse with `msg(...)`.

**Why:** LinuxCNC `M60` exchanges pallets and pauses the program; retracting Z first with spindle and coolant off prevents collisions during the pallet shuttle, and refusing when `palletChanger` is false or `retractMethod` is `"none"` avoids unsafe or unsupported pallet changes.

**Considered and dropped:**
- Emitting `M60` without checking `machine.palletChanger` or `retractMethod`: unsafe on machines without a pallet changer or when retract is disabled.

**Cost to change later:** Low — confined to `Machine::pallet_changer` and `linuxcnc.cps`.

## Reference

- LinuxCNC G-code and M-code reference: `M60` (Pallet Shuttle and Program Stop — exchanges pallets and pauses the program until cycle start).
