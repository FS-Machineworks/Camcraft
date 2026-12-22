## #8143 - Speeds, feeds and suggestions read the setup's stock material

**Decided (owner, 22 Dec).** An operation uses the material in force for its
setup: the setup stock's material, else the document's
(`stock_material::in_force`). An operation offers no material choice of its
own. Every reader of a cutting row, a suggestion, a rating or a power
estimate uses that one function.

**Per-operation speed (owner, 22 Dec).** A tool has cutting rows for
different materials. Each operation takes its spindle speed from the tool's
row for the material in force for its setup (`cutting_rows::rpm_in`: the row
naming it, else the `Unknown` row, which is the tool's own `rpm`), unless the
operation states its own speed. Nothing on the tool entity moves when a
material is stated. The one answer is read at the post (`posting::posted_rpm_in`:
the S word, the machine's spindle checks, the belt range, the workholding
limit, the setup sheet), and at generation (`tool_gate::job_tool` hands the
generator a tool with that speed), so S and a feed computed from S cannot
disagree: a tap's F is the pitch times the operation's own S. The stamp of a
tap digests that speed.

**Dropped.** First design: seed the tool's running rpm from the material that
its operations share, and refuse a tool whose operations differ
(`shared_tool_rows`). One shared speed was the wrong model for a tool with a
row per material; the owner replaced it. The gate kind is removed.

**One row, written and shown.** Apply suggestion writes the speed and the feed
together into the row in force for the operation's setup (the row naming the
material, else the `Unknown` row, stored on the way): `cutting_rows::with_row_speed`.
The Feeds tab shows the speed that posts and names its source ("from the Mild
steel row"); typing in its Spindle speed field writes that same row, so the
edit changes what posts. The operation's own spindle speed is still the way
to run one operation apart from the row. A raised running feed on the tool
still does not raise a row's rating (#2724).

**Stamp and chip load.** The stamp digests the speed that posts for every
operation that spins the spindle, when it differs from the tool's own speed
(a tool whose row speed is its own writes no byte, so old stamps stand). A
saved project whose speed now comes from a row reads out of date once. The
machine check judges the feed against the speed that posts
(`chip_pair::problem`): where the posted speed differs from the tool's own, the
operation has no speed of its own, and the material, tool material and flutes
are stated, a chip load over the table's limit blocks the post by name. Pairs
that did not change are not judged anew. The machine-limit fix text now names
the row and the operation's own speed.

**Typed feeds stay.** #890 and #2015 asked that an operation on a stock of
material X post X's row and that old files load unchanged. They did not ask to
overwrite a number the user typed; that was an implementation choice. A
material change now re-seeds a feed, stepdown or stepover only while it is
still the previous row's number or the kind's own seed
(`cutting_rows::reseeded_params`). A typed number stays; undo still restores
exactly. The existing fixtures that made an operation with explicit numbers
now start from the `Unknown` row's numbers.

**Test changed (item 5).** `cutting_unknown_row.rs` said "the tool's spindle
follows the document's material, not a stock's". That was the #2015 rule
(a tool is shared, so only the document may move it). It is the bug of this
issue: with the steel stock the spindle ran the Unknown row (6600 rpm instead
of 1500 rpm for the drill of the issue). The test now says each operation runs the
speed of the tool's row for the material in force on its setup.

**Operation page.** The "Workpiece material" combo queued `SetWorkMaterial`
(the document). It is now a read-only line ("Mild steel (stock of Setup1)")
and an "Open Stock page" button. `SetWorkMaterial` stays at the document
level (MCP `set_work_material`, the project file).

**Old projects.** Nothing seeds on load and no stored number moves. The
posted S of an operation changes only where its tool has a row for the
material in force that differs from the tool's own speed (it used to run the
tool's own). The toolpath depends on the speed only for a tap, so the tap's
stamp digests the setup's row speed (`stamp_tool`, `Tap` arm): a saved tap
whose row speed differs reads out of date once and regenerates. For a tool
without such a row the bytes are unchanged, so `GENERATOR_OUTPUT_VERSION`
stays. The post is read live, so a changed S needs no stamp.

### Audit: every reader of the material

| Reader | Read before | Now | Note |
|---|---|---|---|
| `cutting::suggest` (milling, drill via `cutting_hole`, taps refused, turning via `cutting_turn`) | document | `in_force(op.setup)` | wrong, fixed |
| `cutting_rows::row_of` | document | `in_force(active setup)` | wrong, fixed (no caller outside tests) |
| `cutting_rows::seed_feed_for_tool`, `retargeted_params` (new op, retarget) | `in_force` | same | already right |
| the S word: `posted_rpm_for` (post, machine spindle checks, belt range, workholding limit, setup sheet) | `tool.rpm` | `posted_rpm_in`: the row for `in_force(op.setup)` | wrong, fixed |
| generation of a tap (F = pitch x S) and its stamp | `tool.rpm` | the same row speed | wrong, fixed |
| `ApplyCuttingData` (speed now, where it writes) | `tool.rpm` | the row in force | wrong, fixed |
| `SetStockMaterial` ops (which ops follow a stock) | the setup's name | the stock entity's name | fixed |
| `AddTool`, `ChangeTool`, `SetWorkMaterial` tool seed, `operation::feed_rating` | document | document | kept: the tool's own numbers are the default row's and the running feed (#2724) follows the document |
| `machine::check_document` power estimate | document | `in_force(op.setup)` | wrong, fixed |
| `ChangeTool` chip-load refusal (`tool_hold`) | document | `in_force(op.setup)` for each op | wrong, fixed |
| UI guided tool copy (`state_guided_tool*`) | document | `in_force(active)` | wrong, fixed (AddTool seeds that) |
| UI operation page "Workpiece material" | document, writable | read only, from `in_force` | wrong, fixed |
| `sheet_report::stock_of` | stock else document | `in_force` | already right, one function now |
| `cut_recipe`, `waterjet_recipe` (waterjet, plasma, laser recipes), `commands/operation/recipe.rs`, `edit_links` | `in_force` | same | already right (pins in `cut_recipe` tests) |
| `agie_inspection`, `agie_profile` (EDM) | `in_force` | same | already right |
| `commands/cutting_data.rs` `ApplyCuttingData` (via `suggest`), `SetWorkMaterial` ops | per-setup | same | already right |
| `mcp` `set_work_material`, `get_job.work_material` | document | same, and `get_job` lists `material_in_force` for each setup | document level on purpose: the document's own value |
| `project/wire.rs` save, `document_copy` census, `schema` | document | same | the document's stored field, not a read for cutting |
| `operation::material*`, `frame`, `area`, `probe` ... `material_of` | - | - | name clash: the uncut stock body, not the workpiece material |

Operation kinds and their path: milling kinds with a feed (`cutting::feed_mut`:
face, contour, pockets, slot, 3D, 5-axis, swarf, bore, thread ...) use
`suggest` tabulated rows (end mill, ball, bull, taper); Drill and taps use
`cutting_hole` (taps are refused by name); Turning and Facing and Grooving
(CSS ops) use `cutting_turn`; Waterjet, Plasma and Laser use `cut_recipe` /
`waterjet_recipe`; Wire EDM and Agie use `agie_*`. Wire, probe and the others
that mount no tool state no material read.

Pins: `stock_material_in_force.rs` (drill: tool untouched, S 6600 -> 1500, undo restores the whole tool and operation; own speed kept through steel, aluminium, steel and undo; one tool in two setups posts each setup's row; end mill pocket; turning; power check; retarget) and `tap_cycle_7453.rs` (a tap's F is the pitch x the steel row's speed, and the stamp goes stale). The changed `cutting_unknown_row.rs` pin reads the operation's speed. Recipe and EDM paths were already right (existing `cut_recipe` pins). No fixture shares one stock between two setups, so that key is not pinned; it reads the stock entity's name.
