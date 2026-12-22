## #7695 - Choice buttons: the chosen one draws in the Parameters-window blue

**What was decided.** The shared choice control (`kit_segments`,
`crates/ui/src/egui_app/layout/segments.rs`) sets the kit's `primary` flag
on its `Segments` config, so every choice row draws its chosen option in
`form_primary` - the SolidCraft Parameters-window blue the tester named -
in the light and the dark theme. The flag is set once in the one control;
no page styles a segment of its own.

**Why.** The issue's open question asks for a comparison with SolidCraft
first. At the pinned kit rev (feb7a6c): SolidCraft's Parameters window
marks its selection in `form_primary`; SolidCraft's own choice rows (the
Preferences window) draw the same kit `segmented` control CamCraft already
draws, with plain defaults, whose chosen highlight is the theme's faint
`selected_bg` pair. The kit exposes the Parameters-window blue through its
own `primary` flag. Setting it once in the adapter gives the expected
highlight on every page with one shared style. The group box is the kit's
own frame (`control_fill` ground plus the `control_border` stroke), and it
is already drawn under both built-in themes (`borders.bevel` is None
there).

**Considered and dropped.** (a) No change: the light-theme highlight
stays faint and the tester's report stands. (b) `workspace_accent`: that
is the SolidCraft viewport-panel look, not the blue the issue names.
(c) A CamCraft-side theme override of `selected_bg`/`selected_ink`:
built-in tables draw the SolidCraft palette (owner decision of
2026-12-06, #6159: conform to SolidCraft in all cases), and the
theme-file override in `skin.rs` is a different law. (d) A gap entry on
#6159: the kit has the control and the style, so it is not a kit gap.

**Cost to change later.** One line in `segment_pick`: removing the flag
returns every row to the default pair at once. If the group frame still
reads too faint for a tester, that is a kit palette matter and goes to
#6159 as a proposal.