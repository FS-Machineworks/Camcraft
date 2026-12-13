# 5556: Pallet change between setups in the LinuxCNC post (M60)

Date: 2026-12-13
Issue: #5556

## Decision

- Added `pallet_changer: bool` (`#[serde(default)]`) to `Machine` in `crates/post/src/machine/def.rs` and exposed it to post scripts as `machine.palletChanger` in `crates/post/src/post/machine_installation.rs`.
- In `assets/posts/linuxcnc.cps`, `onSection()` tracks `lastPallet` from `currentSection.pallet`. When a setup changes pallet:
  - If `!machine.palletChanger`, the post refuses with a diagnostic (`pallet change requested between setups (...), but the machine has no pallet changer`).
  - Otherwise, it stops spindle (`COMMAND_STOP_SPINDLE`), turns coolant off (`COMMAND_COOLANT_OFF`), retracts Z (`writeRetract(Z)`), and writes `M60` (LinuxCNC pallet shuttle and program stop).

## Reference

- LinuxCNC G-code and M-code reference: `M60` (Pallet Shuttle and Program Stop).
