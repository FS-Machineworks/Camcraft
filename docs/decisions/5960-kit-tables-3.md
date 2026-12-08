## #5960 - Machine editor overview on the SolidCraft kit table (slice 11, third PR)

**What was decided.** The machine editor window's overview (the label |
value rows under its inputs) draws through the SolidCraft kit's
`table_custom`, compact and headless, in the new `machine_table.rs`. The
setup's Machine page keeps `machine_grid.rs` (an `egui::Grid`); that
file's `ROW_GAP` constant, which only the editor used, is gone.

**Why the Machine page stays.** A first try moved the page too. At the
kit's compact row height (`control_height`, 28 points; `TableDensity` has
only `Regular` and `Compact`) the nine rows are far taller than the
roughly 18 points of the touching rows. Its "Change machine" title then
fell into the Close footer band at 720 px, and
`the_machine_page_buttons_fit_without_scrolling_at_720_px` (#2105) failed.
Making it fit would need a local row height or a layout change, which is a
look-alike, so the page was left alone.

**Kit gap (proposal to SolidCraft).** A dense table mode of about 18 to 20
points for read-only property grids. With it the Machine page can move
too, and #5960's machine overview item is done.

**Behaviour kept.** The rows are read-only and have no command. The
values come from `Machine::rows`, as before.

**Long values.** A value wider than its cell is cut by the kit and the
whole value shows on hover (the kit's cell tooltip); the rows do not grow.
Before, values wrapped onto more lines.

**Keyboard and AccessKit.** Each kit row is a button: Tab reaches it. A
row that takes focus, or whose label cell gets an AccessKit
scroll-into-view, asks the kit to reveal it (`Table::reveal_row`, through
`kit_table::revealed`). The row is named "label value" so the label cell
is the one node named with the label alone. Cells use `Text::Cell`; the
semibold face of `NameCell` is not used (the label is no longer bold).

**Deviations.** The label column is no longer bold; the editor's rows
are about 10 points taller than the old grid's. The window therefore grows
longer (its animation, about 23 points a frame) when a condition is added:
`add_condition_then_apply_is_one_undo_step` waits 15 frames instead of 10
before it clicks Apply, since the click missed a button that was still
moving.

**Considered and dropped.** Moving the Machine page with a local row
height: it would be a look-alike of the kit.

**Cost to change later.** Low: the page moves by calling `machine_table`
once the kit has the dense mode.
