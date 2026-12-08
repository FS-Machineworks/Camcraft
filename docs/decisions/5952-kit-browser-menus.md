## #5952 - Browser row menus on the kit's `NodeMenu::Items` (part 2)

**Decided.** A secondary click, or Shift+F10 on a focused row, opens the
kit's own menu. CamCraft gives each menu row to the kit as
`NodeMenu::Items` (`egui_app/browser_menu.rs`). The kit builds the items only
while the menu is open. A pick comes back as `Event::Action` and runs as the
same undoable command as before. The kit gives the arrows, Enter, Escape and
the accessible names.

- The rows, their order and their disabled states are the old menus' rows:
  `tree_menu::lines` (operation, setup Operations row, entry) and
  `fixture_menu::menu_rows` (model, model group, tool, Fixtures). Headings
  are kit headings.
- CamCraft's own menu panels are deleted: the hand-drawn Areas in
  `tree_menu.rs` and `fixture_menu.rs`, and their row geometry.
- `Act::Menu(ix)` stays, as the note that a menu opened: it activates the
  setup of a setup's Operations or Fixtures row (as before), clears an armed
  retype, and records the target in `state.tree_menu`. The kit owns open and
  closed.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in all
cases, uses the kit component as is, and puts only its own content inside.

**Deviations, each forced by a rule or a missing kit part:**

1. *No default answer on Enter.* The kit menu's first Enter picks the first
   live row. A tool's menu has one live row, Delete. So a tool's Delete needs
   a second pick (the first pick arms it, the row then reads "Confirm
   delete"), as the operation retype already does. The operation's own
   Delete is not the first live row and is undoable. A kit gap to report on
   #6159: a menu cursor should not start on a decision row.
2. *Dark kind rows.* A kind that the machine does not admit is now a dark
   (disabled) kit item. The old menu showed it dim in the picture, reported
   it as not live, but still queued the retype so that the command door
   refused it by name. The state is the same; the pick is not possible now.
   The command door (`family_gate`) still refuses the retype on every other
   path (MCP, the page).
3. *Menu place.* The kit places its menu at the pointer (or at the focused
   row for the keyboard) and keeps it on screen. The old menu hung under the
   row. The dropdown tokens of the old panels (`menu_width`, `menu_gap`,
   `menu_pad_x`) no longer apply to the Browser menus. Two checks of
   `dropdown_theme.rs` that measured the old panels are removed.
4. *Browser-build tips.* A row that the browser build cannot run (a file
   picker, the fixture library) keeps its tip: the kit item is off with the
   same capability note (`browser_files::refusal`). It is a note about the
   build, not a failure reason.
5. *Menu state.* `State::browser` is taken out of the state for the pass in
   which the kit draws the Browser, so the item builder can read the state.
   It is put back before the acts run.

**Not in this PR.** Part 1 left the rows; nothing of the kit's search field or
the glyphs moves here.

**Dropped.**
- A local menu widget that is anchored under the row: a look-alike, ruled out.
- Keeping `NodeMenu::Host` for the tool menu only: it would leave two menu
  paths.

**Cost to change.** `browser_menu.rs` is the one mapping from CamCraft's menu
rows to kit items. When the kit gets a danger-aware cursor, the tool's second
pick (`fixture_menu::pick`) is deleted.
