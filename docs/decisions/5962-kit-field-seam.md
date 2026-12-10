## #5962 - The form seam's fields fill the kit row (slice 2)

**Decided.**

1. **Control order.** A seam row (`prop_row`, `prop_row_hint`,
   `prop_row_wide`, `text_row`, `auto_value`, `auto_opt`) lays its
   controls left to right, in the order the page draws them. This is the
   kit's order, and it is now also the Tab order on screen. Slice 1 kept
   right to left.
2. **Fields fill the column.** A seam field in a kit row takes its share
   of the control column, as the kit's own fields fill theirs: `num`,
   `num_feed`, `num_plain` (and their `_row`, `_named`, `_by` forms),
   `num_narrow`, `num_unit`, `int_range_row`, `value_with_unit`,
   `drag_sized_row` and `text_row`. The other controls of the row (a check
   box, a dropdown, a button, a read-out) keep their own width. The fields
   share what is left in equal parts, never under 40 pt. Outside a kit row
   a field keeps its old width (`CTRL_W`, or 62 pt for `num_narrow`).
   `drag_row` keeps the width its caller gives.
3. **The rest is measured.** The width of the other controls is known only
   after the row drew. A row that mixes fields with other controls keeps
   that width for the next frame (`layout/kit_fill.rs`). A field never
   takes more than the room left, so a control drawn before the field is
   never pushed out; a control drawn after the field can be clipped on the
   first frame only. The memory holds only the mixed rows, and it drops a
   row that was not drawn in the last frame (len pin). It holds no document
   data, so a document open needs no clear. Its key is the slice-1 row key
   (ui, label, count); the value is a layout measure of the last frame, not
   a cache of document data, so the `doc_version` key rule does not apply.
4. **Text rows on the kit.** `text_row` draws the kit's text field
   (`text_field_reserving`) in place of a native `TextEdit` with the kit
   bevel. `kit_bevel` is deleted. `id_salt` keeps the field's identity
   (`push_id`). The `width` argument is the width outside a kit row only;
   every caller draws in a kit row, so it is unused there.
5. **Rows written for right to left keep their look.** The rows that drew
   in reverse on purpose now draw in reading order: the height row
   (reference, then offset), the Z and radial offset rows (box, then the
   echo), the mesh frame vector (X, Y, Z), the helix row (field, then
   "deg"), the machined-side row (side, then the flip), the quality preset
   radios (Performance first). `radio_pair` draws `second` first, so its
   callers keep their order without a change.

**Why.** Owner decision of 6 Dec 2026 on #5962: conform to SolidCraft in
all cases, no local look-alike. The kit's text editors fill the width they
get, and the kit row lays out left to right. A fixed 96 pt field in a
300 pt column left most of the column empty and put the fields at the far
right, away from their labels. Left to right also makes the screen order
the Tab order.

**Dropped.** Fill only when a field is a row's single control (cannot be
known before the row draws). Keep right to left and fill (a field drawn
first would take the whole column every frame). A fixed 112 pt field (still
a local width, not the kit's rule). Changing the order of the 48
`auto_value` / `auto_opt` rows back to field-then-toggle (the hold logic
reads the toggle's response before the field, and the draw order is the Tab
order). Moving the dropdowns to fill as well (the choice module is not
this slice; dropdowns keep `CTRL_W`).

**Cost to change.** Small. The fill rule is one module
(`layout::kit_fill`): `controls` and `field_width`. A visual change: the
check box of an Auto row now sits left of its field, and the Browse button
of the post dialog's output folder sits left of the path field (that file is
in an open PR, so it is not reordered here). Dropping the `width` argument
of `text_row` touches its 17 callers; a later slice can do it.
