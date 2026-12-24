## #6898 - First slice of app-owned serializable `Request` enum and `Session::apply`/`replay`

**Decided:** Add `crates/app/src/request.rs` defining `pub enum Request` (`Serialize`, `Deserialize`, tagged `#[serde(tag = "op", rename_all = "snake_case")]`) plus `Session::apply(&mut self, &Request)` and `Session::replay(&mut self, &[Request])` in `crates/app/src/session.rs`.

This first slice covers 24 core document/setup/tool/entity domain commands (`Undo`, `Redo`, `SetUnits`, `SetStockBox`, `SetStockCylinder`, `SetStockFromModel`, `SetRawStockOnly`, `SetStockMaterial`, `SetWcs`, `SetWcsFlip`, `ClearMachine`, `LoadBuiltinMachine`, `SetToolNumber`, `DeleteTool`, `DuplicateTool`, `RenameTool`, `DeleteEntity`, `DuplicateModel`, `SetSetupWorkholdingRpm`, `SetSetupWcsFromPivot`, `SetSheetJob`, `SetPartInSpindle`, `SetTableStation`, `FaceToSize`). It validates through existing `camcraft_app::commands` constructors with zero new dependencies on `camcraft-geometry` or `camcraft-tools`.

**Why:** Keeps the change additive and free of merge conflicts with `#7219` (open PR `#7358` on `script/mod.rs` and migrating UI `State` to hold `Session`) and the 120+ UI tests constructing `CommandKind::...`. It delivers the serializable wire form, `Session::apply`/`replay`, JSON round-trip, and a replay test producing an identical saved document.

**Remaining:**
- Migrating the remaining domain variants of `CommandKind` (`crates/ui/src/state.rs`) into `Request`.
- Routing UI dispatch (`crates/ui/src/state.rs`) through `Session::apply` once UI `State` owns `Session` (`#7219`).
- Routing MCP tool calls through `Request` / `Session::apply` (`crates/app/src/mcp/`).
