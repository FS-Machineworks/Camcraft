## #5957 - The Settings window on the kit Preferences window (part 1: frame, pages, search)

**Decided.** The Settings window is SolidCraft's kit Preferences window
(`solidcraft_ui_kit::prefs_window`) as it is: its title bar, page list,
search over every page, Restore page defaults, and OK / Cancel / Apply
over a snapshot. CamCraft's own window frame and page list
(`window_chrome::window` + `selectable_label` list) and the per-section
"Reset to defaults" buttons are deleted. The pages keep CamCraft's rows
inside the kit window. Owner decision of 6 Dec 2026: "Conform to
SolidCraft in all cases"; the Settings window uses the kit window as is,
with OK / Cancel / Apply.

**Supersedes #3025.** The apply-at-once design of #3025 (each choice kept
in the per-user file at once) is replaced: a choice still shows at once,
but `prefs.json` and `view.json` are held while the window is open
(`State::prefs_hold`, `state_settings.rs`). Apply writes them and keeps the
window open; OK writes them and closes it; Cancel, Esc, the title bar's
close and the app bar's gear put every setting of every page back from
the snapshot taken when the window opened (or at the last Apply) and
write nothing that the window changed. A cadmpeg path typed while the
window is open waits for Apply too.

**Undo.** None of these settings is undoable today (they are per-user,
outside the project and the history, #877), so Apply makes no undo step.
The issue body's "one command batch with one undo step" is not taken in
this PR: the brief limits Apply / OK to the existing setters.

**Search.** The kit searches what its pages draw through its own rows.
CamCraft's rows still draw through the form seam, so each row goes through
a small adapter (`settings_rows::row`) that makes the kit's public
`settings_search` calls in the order the kit's own blocks make them. A
row is found by its label or its help; a page's name finds its rows.

**Words.** The kit reads its own words by id (`prefs.search`,
`prefs.search_empty`, `prefs.restore_page_defaults`, `ui.close`). CamCraft
installs a small English catalog of its own words for them
(`layout/kit_text.rs`), through the new direct dependency
`solidcraft-ui-text` (same pin as the kit, already in the lock through the
kit). PRs #6026 and #6035 add the same dependency and their own catalogs;
the kit keeps the first catalog list installed in a process, so the
catalogs must become one list in `layout/kit_text.rs` when they meet.

**Unavoidable deviations, listed.**
- Enter in the window does not press OK: the kit's Preferences window
  turns Enter off for its fields (`Window::fields`) and uses Enter to open
  a search result. Esc is Cancel (a first Esc clears a search).
- The page icons are kit icon names that CamCraft's icon set does not hold
  yet (`prefs_appearance`, ...): they paint nothing until the icon set
  grows (#5889).
- Restore page defaults is shown on the read-only pages (Graphics device,
  About) too, where it does nothing: the kit shows it on every page.
- A failed restore or write is named in the Issues card (the refusal
  path); the kit keeps the window open after a failed restore, as it does.

**Dropped.** Moving the rows onto the kit's own rows (`settings_block_hint`)
now: it changes every row's look and its accessible names, and it is the
pages part (the second PR, with the Appearance page after the kit bump
#5956). A kit option for apply-at-once hosts: the owner decided to conform.

**Cost to change later.** The snapshot is one struct (`SettingValues`); a
new setting on a page adds one field and one line in the restore.
