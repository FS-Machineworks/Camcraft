## #5964 - The built-in themes come from SolidCraft's look

**What was decided.**

- The theme switcher lists the kit's built-in themes
  (`solidcraft_look::themes::BUILTIN`) after Dark and Light, in the kit's
  order and under the kit's names. A document stores a kit theme as
  `ThemeRef::Named(<kit id>)`. The kit's reader
  (`solidcraft_ui_kit::theme_files::read_builtin`, then `resolve` with the
  options at their defaults) reads them.
- The short theme lists (the ribbon's Theme door and View > Theme) do
  not list the kit's themes: about thirty rows would run the door's list
  off a 720-point window, past its colour-vision rows. They get one row,
  "More themes...", that opens the Settings window on Appearance, whose
  theme list (a scrolling combo box) has every theme.
- Each kit theme becomes a CamCraft token table through the existing map
  `from_solidcraft`. The kit palette gives the chrome: grounds, text,
  hairlines, accent, field fills, selection, the viewport ground, radii and
  type sizes. The CAM groups (viewport furniture, tool drawings, overlays,
  verdict, warning and refusal inks, mount marks) and the dense geometry
  come from the classic table of the theme's ground (`CLASSIC_DARK` or
  `CLASSIC_LIGHT`, picked by the lightness of the kit panel). No CAM group
  becomes a key of a kit theme file.
- A kit theme publishes the kit's own resolved palette to the kit controls
  (`solidcraft_theme::set_custom`), and the menu bar and the window chrome
  use that palette. Dark and Light still publish no custom palette.
- A theme file in the kit's format (`solidcraft-theme/1`) loads through the
  kit's reader into the same kind of table. A `camcraft-theme/1` file loads
  through CamCraft's reader as before: that reader is the converter of the
  old format, and its keys (CAM colours and geometry included) stay valid.
- The kit's reader checks a theme's `icon_palette` against the installed
  SVG icon set. CamCraft installs no kit icon set (it draws its own icons),
  so the shell removes `icon_palette` from a kit theme before the kit reads
  it. A user's kit file that has one gets a note. The table colours no
  CamCraft drawing.
- Each table, kit theme or file, passes CamCraft's readability gate
  (`contrast::readable`) or is refused by name.
- The colour-vision gate (`colorvision::gate`: the WCAG body tier for the
  warning, refusal and missing text inks and CIEDE2000 `MIN_DE00` for the
  text pairs, as the remap's eye sees them) now also runs when a theme is
  worn: under an active remap, a theme that fails it is refused by name in
  the status line and the current look stays. Before, only the pick of a
  remap and the restore of the preferences ran it. In Off every listed
  theme passes.
- `every_theme_clears_the_colour_vision_gate` pins this: Dark, Light and
  each committed theme file clear the gate under each remap; each kit theme
  clears it or is refused under that remap. At this kit rev the kit
  themes that some remap refuses are amber-phosphor, catppuccin-mocha,
  cupertino, green-phosphor, gruvbox-dark, gruvbox-light, nord,
  nosferatu, one-dark, platinum-9, solidcraft-95 and tokyo-night. CamCraft's remap text inks are tuned
  for its own two grounds; this is not changed here.
- The kit's reader lives in the shell (`crates/ui`), because the full kit
  stays out of `camcraft-ui-kit` (decision 655). The shell installs the
  converted list and the file reader into `camcraft-ui-kit` once per
  process (`theme_files::install_kit`). No new crate enters the lock.

**Why.** The owner's decision of 6 Dec 2026: conform to SolidCraft in all
cases. The built-in themes are the kit's. The two tables that the shell
wore before (Dark and Light) are already SolidCraft's dark and light
palettes, so they do not change and no snapshot pixel moves.

**Considered and dropped.**

- A second column of kit themes in the Theme door: the door's geometry
  (one 260-point column, clamped on a narrow window) is pinned by the
  dropdown tests, and two columns do not fit a narrow window.

- Replacing CamCraft's `Tokens` with `solidcraft_theme::Tokens`, and
  deleting the classic tables: the kit has no field for the CAM groups and
  for about 30 of CamCraft's geometry tokens (row and control heights, tree,
  op tab and menu metrics), so the tables would move every pixel of the
  snapshots. That step waits for the kit gap below.
- Converting `camcraft-theme/1` files into `solidcraft-theme/1` text: the
  kit format cannot carry the CAM colours and the geometry keys that those
  files may spell, so a conversion would drop a user's values.
- Letting a kit theme keep CamCraft's own accent fill and text-on-accent
  rule as a theme file does: kept for the text on the accent (the better of
  white and black, `contrast::on_fill`), because the kit's `on_accent` is
  tuned for the kit's own fills.

**A kit theme that CamCraft refuses.** The kit's `solarized-light` theme
reads 4.3:1 for body text on its panel header (CamCraft's `ink_alt`),
under CamCraft's 4.5:1 floor. CamCraft's readability law refuses an
unreadable table by name, so the switcher leaves that one theme out and
logs why; a test pins that it is the only one. This is a finding for
SolidCraft, not a local copy of the theme with other colours.

**Known gap (a proposal for SolidCraft).** A `solidcraft-theme/1` file
cannot carry a host's own token group. Proposal: a namespaced
`extensions` object, keyed by host (`"extensions": {"camcraft": {...}}`),
that the kit's reader keeps and hands to the host unread, and that its
writer (`export_file`) writes back. CamCraft would then put its CAM colours
and dense geometry there, and a CamCraft theme could be one kit file.
Until then a kit theme file wears the classic CAM groups of its ground.

**Cost to change later.** When the kit gets `extensions`, the
`camcraft-theme/1` reader can write kit files with a CamCraft extension,
and the classic tables can shrink to the CAM groups. The switcher rows and
the stored `ThemeRef::Named(<kit id>)` stay.
