## #5958 - Machine editor and tool shape editor on the kit Window (part 5)

Decision taken unattended (owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft).

Chosen: two draft windows draw through the kit `Window` (`solidcraft_ui_kit::Window`) with the glue `kit_window::editor`: the machine editor and the tool shape editor. The kit supplies the title row, its close button, the bounded scrolled body and the footer. The bodies stay CamCraft's. The inner scroll areas of both windows are gone: the kit body scrolls.

- `kit_window::editor` is the kit's `fields` form with `keep_open_on_escape`. Enter belongs to the fields. Escape never closes it: both windows hold a draft the user is typing, and no key may throw it away. Only the title row's close closes it and drops the draft. This follows the owner rule "no decision prompt answers on Enter" (https://github.com/NeoTech/Camcraft/issues/6176#issuecomment-7513967657) for forms too.
- Machine editor: the footer has Apply (primary) and Revert to mounted. Apply queues one `EditMachineApply` and keeps the draft until the command's verdict, as before. Revert copies the mounted machine back into the draft. The window is 940 points wide (its axis rows and tables need it; wrapped text broke them) and no longer resizable (the kit window has a fixed width).
- Tool shape editor: no footer. The title row's close replaces the old "Close" button at the foot of the window; a refusal stands at the end of the scrolled shape. The window is 560 points wide as before.
- Tests: the machine editor's window-only harnesses install the theme through `machine_editor::test_frame` (the kit window needs the theme's fonts). The layout test of the shape window now asserts that Close is the title row's button, above the profile controls.

Not moved in this part (named in the PR): the G-code viewer (`gcode_view.rs`: a resizable window whose cursor law reads the scroll geometry), the fixture library modal with its two inline confirms (Replace, Delete from library) (`fixture_library_dialog.rs`: six bodies with their own buttons), and the two guided-setup wizards (`guided_setup.rs`, `guided_tool.rs`: Back, Next and Cancel need the kit's left slot, and about 1500 lines of layout tests pin their geometry). Held by open PRs: Post refused, Report an issue (#6153), Settings (#6058), tool library (#6158). `window_chrome.rs` stays until the last user moves.

Kit gaps for #6159: a closable body window with a footer-less form that keeps a draft needs `fields().keep_open_on_escape()` and an empty footer; a named form window with a third footer action in the middle reads as "Revert" between Apply and nothing, a left-slot form of it would be clearer.

Dropped: a local look-alike frame; Escape handling inside each window file; a Close button in a footer next to the title row's Close.

Cost to change later: small (one glue function and two call sites).
