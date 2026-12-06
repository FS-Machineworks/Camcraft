## #5952 - Browser rows on the SolidCraft kit's Browser (slice 2, part 1: rows)

**Decided.** The Browser tree is drawn by `solidcraft_ui_kit::browser::Browser`
(`egui_app/browser_kit.rs`). CamCraft gives the kit one `Node` for each row of
its own tree data (`browser_tree`, `tree_rows::Row`, `Leaf`) and maps the kit's
events to the same commands as before: `Click` to the row's click law,
`Eye` to the view toggle, `Activate` to `ActivateSetup`, `Fold` to the
`FoldMemory` that replaced `browser_expanded` and `expanded_model_groups`,
`Move` to `ReorderOperation`, `Menu` to the existing row menus, `Rename` (the
kit's name editor) to the model group's `Rename`. CamCraft's own row drawing
is deleted: `painted::tree`, `tree_glyphs.rs`, `tree_disclosure.rs`,
`tree_badges.rs`, the state column painter of `tree_state.rs`, the
operation drag line and the model group name editor.

**Why.** Owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft in all
cases, uses the kit component as is, and puts only its own content inside.

**Deviations, each forced by a rule or a missing kit part, each to go:**

- *State word.* The kit row has no clickable state word (gap 1 of the kit
  migration plan). Interim as planned: the row wears the kit's warning or
  error mark (`Row::status`), and a refused row (failed, blocked, post
  refused) has a trailing "Show in Issues" action that opens the Issues card
  (`LayoutRequest::ShowIssues`). A quiet or warned row shows its word as the
  kit row's count text. A refused row shows the mark and the action, not the
  word: at the Browser's width the kit row cuts its trailing texts before the
  name, and "Con…  refu…" named nothing. The word stays the row's accessible
  value and starts its tooltip; the refusal stays visible in the row (Prime
  Directive: a refusal is never silent). A row with a state carries its other
  text (warnings, flow marks) in the tooltip, for the same reason.
- *Row glyphs.* The kit draws icons by name from the installed set, on a fixed
  64-unit grid with no `viewBox`. CamCraft's row glyphs are 24-grid SVGs and
  PNGs, and SolidCraft's own artwork needs written permission (LICENSE-BRAND
  3a). Until the glyphs are kit masters (#5889 P2), CamCraft paints its own
  glyph texture into the kit's 16-point icon slot (the row names an icon the
  set does not know, so the kit lays the slot out and paints nothing there).
- *Eye and marks.* Four kit masters were added to CamCraft's set, our own
  strokes on the 64 grid: `eye`, `suppress`, `warning`, `error`. Without them
  the kit paints no eye.
- *Accessible names.* The kit row publishes registry handles, not AccessKit
  names. CamCraft adds "Browser: <name>" (with the state word as value) to the
  kit's row response, and hover-only "Hide/Show <name>" and "Expand/Collapse
  model group <name>" nodes over the kit's own targets. They draw nothing; a
  click there lands on the kit row.
- *Drop after.* The kit has drops before a row and into it. An operation row
  takes both: before is "before", into is "after" (`ReorderOperation.after`).

**Not in this PR (split).** The row menus still open CamCraft's own menu
panels (`NodeMenu::Host`), anchored on the kit row's rect; they become
`NodeMenu::Items` in the next part, with the menu slice. The kit's search
field and Shift range select are off: search needs the rows of closed
branches too, and CamCraft's selection is one entity.

**Dropped.** Keeping `painted::tree` with kit tokens (a local look-alike, which
the owner ruled out); a kit rev bump (the pin has every module used here).

**Cost to change.** The interim state word, the host-painted glyph and the
accessible-name nodes are each one function in `browser_kit.rs`; when the kit
gains a row state slot and the glyphs become kit masters, they are deleted.
