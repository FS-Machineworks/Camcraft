## #5962 - The form seam's rows on the SolidCraft kit row (slice 1)

**Decided.** `prop_row`, `prop_row_wide`, `prop_row_hint`, `text_row`,
`check_row` (and `check_row_with`) draw each row through the kit's row
(`solidcraft_ui_kit::sized_row`, with `settings_form` for the label column
and `with_row_label_tooltip` for the help). The kit paints the label, its
hover text and the row height (`control_height`, 28 pt). Every public
signature stays, so the page files do not change. Two exceptions: the two
callers of the removed `row_label_id` (`tool_catalog_rows.rs`,
`tool_body_assembly_page.rs`) now call `name_by_row`.

1. **Label width.** The label column is half the row, at least 1.6 x the
   kit's `form_label_width` token (the kit's widest label column), and never
   so wide that a compact control (`CTRL_W`) loses its room. The gutter is
   the kit's `space_14`. `LABEL_W` (120 pt) is deleted. `consequence` lines
   up with the control column, and `prop_grid` uses the same floor.
2. **Names.** A control in a kit row has ONE accessible name: the row's
   text. The kit's own controls take it from the kit row's tag.
   `name_by_row` gives it to native egui controls (`set_label`). Inside a
   kit row there is no `labelled_by` relation. A page's own `named_by`
   row (a `Grid` row) keeps `labelled_by`. Pinned by
   `layout::kit_row::tests::a_row_names_its_kit_and_native_controls_once`
   and the changed assertion in
   `form_seam_controls_preserve_labels_clicks_and_accessible_names`.
3. **`hint` after a row.** The kit sets a row label's hover text only
   before the row draws. A `hint` that a page gives after its row is kept
   for that row (key: parent ui id + label) and shows from the next frame
   on. The memory holds only rows with a hint or a tall control, and it
   forgets a row that was not drawn in the last frame (pinned by a len
   test).
4. **Tall controls.** The kit row clips its controls to its height. A row
   whose controls need more (the tool's notes field) keeps the height it
   needed and draws the pass again (`request_discard`), so nothing is cut.
5. **Control order.** The controls stay right to left in the control
   column, as before. Multi-control rows keep their order and keyboard
   order. The fields fill the column in slice 2 (the field seam).

**Why.** Owner decision of 6 Dec 2026 on #5962: conform to SolidCraft in
all cases, no local look-alike. The kit's own label column (70 to 112 pt,
by the widest label of a kit form scope) cuts most CAM labels, and the
pages are not inside a kit form scope. Half the row with the kit's widest
column as the floor keeps the labels readable and the rows aligned. One
name per control is what the kit does for its own controls. A screen
reader then does not read a name from two sources.

**Dropped.** The kit's per-form label column (labels cut, and the rows of
one page would not line up without a page-wide scope). A fixed 112 pt
column (cuts long labels on a wide pane, which
`property_label_uses_spare_panel_width` forbids). Keeping `labelled_by`
next to the kit's name (two names). A hidden label node for `row_label_id`
(a second Label node with the same text breaks role queries). Clipping a
tall control (it hides a field).

**Cost to change.** Small. The label rule is one function
(`layout::kit_row::label_width`). The naming rule is `name_by_row`. If the
kit gets a post-draw label tooltip or an auto-height row, the row memory
in `layout/kit_row.rs` goes away. The 28 pt kit row makes pages taller
than the old 18 pt rows. The fit rule (actions reachable at 1280x720)
holds through the page scroll.
