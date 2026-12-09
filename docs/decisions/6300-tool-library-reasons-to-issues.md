## #6300 - Tool library window: reasons go to the Issues card (slice C)

**Decided.** The tool library window shows a state word where a page printed
a reason. Each reason is a row of the Issues card, level Failed for a refusal
and Review for a warning, cause "Tool library: ...", fix "Open tool library".
The Tool-scope refusal of the last command is read at row time from the state
(`error_for`). The reasons that a page derives from its draft (assembly
check, stack values, convert preview, holder form check) are posted by the
page while it draws into `ToolLibraryView::reasons`.

**Why.** Owner rule on #6176: surfaces show only a state word, every reason
goes to the Issues card. Posting from the draw keeps one source for the text
(the page's own check) and costs no second computation. The list is cleared
at the start of each frame (the window header) and lives in the view, so it
cannot grow and it goes with the window. A len test pins both.

**Dropped.**
- A stored copy in `State`: a second owner of the same text, and it would
  outlive the window.
- Deriving the rows in the card from the state alone: the card would repeat
  the page's gating (which tab, which tool kind) and call cached views that
  need a mutable state.

**Not done in this slice (listed on #6300).** Files that open PRs change:
My library page and its delete prompt (components.rs, #6297), the outline
editor refusal (outline.rs, #6284 and #6298), the recipes "Suggest" status
(recipes_actions.rs, #6153). The disabled-hover reasons of the recipes
(recipes_speeds.rs) and the Left-hand tap hint (tool_settings_grid.rs, shared
with the Properties tool page) stay: the first is a tooltip on a disabled
control (the audit asks the owner), the second needs a row that exists
outside the window.

**Cost to change later.** One module (`issues_card/tool_library_reasons.rs`)
and the `post_tool_reason` calls of five pages.
