## #2067 - Property form sizes and the button height come from the theme

**Decided** (unattended): six new geometry tokens in `camcraft-theme/1`:
`form_label_w` (120), `form_ctrl_w` (96), `form_group_gap` (6),
`form_grid_gap_y` (4), `form_group_inset` (2) and `button_h` (24). They
replace the consts `LABEL_W`, `CTRL_W` and `GROUP_GAP` of
`layout/form.rs`, the `prop_grid` row gap, the `group_open` body margin, the
five page-local `BUTTON_H` consts and the two 24 px heights in the action
bar. The shell reads each one through `layout/form_metrics.rs`, which clamps
it again. Both built-in tables carry the old numbers, so the dark and light
layouts do not move.

**Why new keys:** the issue allowed reading `item_spacing_y` or
`control_height`. But `item_spacing_y` is 3, not 4, and `control_height` is
18, not 24. Reusing them would change the default layout, which the issue
says must stay.

**Dropped:**
- A nested `form` struct inside `Tokens`. Every other geometry token is
  flat, and the file keys are flat.
- Changing the local `CTRL_W` of `heights_row.rs` (96 + 62 + 8) and of
  `viewport_bar.rs` (340). The issue does not name them, and they are other
  widths.

**400-line law:** `theme.rs` was at 404 lines. `ribbon_h` and `status_h`
moved unchanged into `theme/metrics.rs` and are re-exported, so their
paths stay the same.

**Cost to change later:** a key name is part of the file format. A rename
needs an alias in the loader.
