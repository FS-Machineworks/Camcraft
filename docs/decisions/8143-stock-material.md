## #8143 - Speeds, feeds and suggestions read the setup's stock material

**Decided (owner, 22 Dec).** An operation uses the material in force for its
setup: the setup stock's material, else the document's
(`stock_material::in_force`). An operation offers no material choice of its
own. Every reader of a cutting row, a suggestion, a rating or a power
estimate uses that one function.

**Tool numbers.** A tool is one entity shared by every setup, and its `rpm`
is the S word of each operation that has no spindle speed of its own. The
tool's running rpm / feed now follow the material that its operations share
(`cutting_rows::running_with`): their setups' materials in force, or the
active setup's when the tool has no operation. `SetStockMaterial`,
`SetWorkMaterial`, `AddTool` and `ChangeTool` seed from it, in the same undo
step. `SetStockMaterial` now also changes the tools (it changed operations
only).

**One tool, two materials.** Where the operations of one tool run in setups
whose materials pick rows with different rpm, one running speed cannot be
right for both. The tool keeps its numbers, and the post refuses the program
by name (new gate kind `shared_tool_rows`, `shared_tool_rows::problems`).
The way out is an own spindle speed on the operations, or one tool for each
material. Dropped: seeding by the last edit (silent wrong rpm in the other
setup); deriving the S word at post time (a tapping cycle's feed is generated
from the stored tool rpm, so S and F would disagree).

**Test changed (item 5).** `cutting_unknown_row.rs` said "the tool's spindle
follows the document's material, not a stock's". That was the #2015 rule
(a tool is shared, so only the document may move it). It is the bug of this
issue: with the steel stock the spindle ran the Unknown row (6600 rpm instead
of 1500 rpm for the drill of the issue). The test now says the spindle follows
the material in force of the tool's operations.

**Operation page.** The "Workpiece material" combo queued `SetWorkMaterial`
(the document). It is now a read-only line ("Mild steel (stock of Setup1)")
and an "Open Stock page" button. `SetWorkMaterial` stays at the document
level (MCP `set_work_material`, the project file).

**Old projects.** No generated output changes for a saved project: nothing
seeds on load, the stored tool numbers are read as before, and the toolpath
reads them as before (tap feed = pitch x stored rpm). So
`GENERATOR_OUTPUT_VERSION` and the stamp terms stay. Two posts can be newly
refused, both on the safe side: a tool in two materials with different rpm
(`shared_tool_rows`), and a hole op rated by the lower of the row and the
running feed in a setup whose stock states another material than the
document (the carve-out of #2724 is gone: the running feed now follows the
tool's material).

### Audit: every reader of the material

| Reader | Read before | Now | Note |
|---|---|---|---|
| `cutting::suggest` (milling, drill via `cutting_hole`, taps refused, turning via `cutting_turn`) | document | `in_force(op.setup)` | wrong, fixed |
| `cutting_rows::row_of` | document | `in_force(active setup)` | wrong, fixed (no caller outside tests) |
| `cutting_rows::seed_feed_for_tool`, `retargeted_params` (new op, retarget) | stock/else doc, plus document for the running feed | `in_force` only | running-feed carve-out removed |
| `commands/tool.rs` `AddTool`, `ChangeTool` (row seed, `follow_running`) | document | `running_material(tool)` | wrong, fixed |
| `SetWorkMaterial` tools | `next` for every tool | per tool, stock-aware | wrong, fixed |
| `SetStockMaterial` | ops only | ops and tools | wrong, fixed |
| `operation::feed_rating` (`problems`, `not_judged`) | document as the running material | tool's running material | wrong, fixed |
| `machine::check_document` power estimate | document | `in_force(op.setup)` | wrong, fixed |
| `ChangeTool` chip-load refusal (`tool_hold`) | document | `in_force(op.setup)` for each op | wrong, fixed |
| UI guided tool copy (`state_guided_tool*`) | document | `in_force(active)` | wrong, fixed (AddTool seeds that) |
| UI operation page "Workpiece material" | document, writable | read only, from `in_force` | wrong, fixed |
| `sheet_report::stock_of` | stock else document | `in_force` | already right, one function now |
| `cut_recipe`, `waterjet_recipe` (waterjet, plasma, laser recipes), `commands/operation/recipe.rs`, `edit_links` | `in_force` | same | already right (pins in `cut_recipe` tests) |
| `agie_inspection`, `agie_profile` (EDM) | `in_force` | same | already right |
| `commands/cutting_data.rs` `ApplyCuttingData` (via `suggest`), `SetWorkMaterial` ops | per-setup | same | already right |
| `mcp` `set_work_material`, `get_job.work_material` | document | same | document level on purpose: the document's own value |
| `project/wire.rs` save, `document_copy` census, `schema` | document | same | the document's stored field, not a read for cutting |
| `operation::material*`, `frame`, `area`, `probe` ... `material_of` | - | - | name clash: the uncut stock body, not the workpiece material |

Operation kinds and their path: milling kinds with a feed (`cutting::feed_mut`:
face, contour, pockets, slot, 3D, 5-axis, swarf, bore, thread ...) use
`suggest` tabulated rows (end mill, ball, bull, taper); Drill and taps use
`cutting_hole` (taps are refused by name); Turning and Facing and Grooving
(CSS ops) use `cutting_turn`; Waterjet, Plasma and Laser use `cut_recipe` /
`waterjet_recipe`; Wire EDM and Agie use `agie_*`. Wire, probe and the others
that mount no tool state no material read.

Residual: a later operation that puts a tool in a second material is judged
at the post (`shared_tool_rows`), not when it is created.

Pins: `stock_material_in_force.rs` (drill 6600/630 -> 1500/120, end mill pocket,
turning, power check, new tool, one tool in two materials) and the changed
`cutting_unknown_row.rs`; each is red on the parent commit except the
retarget and the recipe pins, which were already right.
