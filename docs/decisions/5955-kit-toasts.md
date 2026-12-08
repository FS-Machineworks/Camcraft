## #5955 - toasts and progress on SolidCraft's toast module

**Decided.** The messages that the shell showed in its own drawing now
show through the SolidCraft kit, over the view (`egui_app/view_notices`):

- The status message is a kit toast (`toast::show`) at the bottom right of
  the view. An ordinary message goes after 6 seconds (`NoticeLifetime`, the
  kit's countdown ring; the pointer on it pauses the count). A message that
  `status_alert::is_alert` reads as a refusal has the error dot and no
  lifetime; it stays until its close is clicked or the next status replaces
  it. The status strip keeps its chips, the Report and Debug info doors,
  the MCP note and the "Regenerate all stale" button; its text line, its
  alert band and its "Copy message" menu are gone. A status longer than
  240 characters is cut in its toast, with the whole text on the hover of
  its words. While an import runs, an ordinary status toast does not show (the
  progress row says it), and a refused post's status does not show (its own
  toast says it).
- Each toast's words are an AccessKit label node over the toast's text
  (clear of its buttons and its close), with the whole text, because the
  kit toast paints its text only. A refusal on the status reads with the
  "! " marker that the strip's line had (#192).
- A refused post is a kit toast with the error dot, no lifetime and no
  close. It goes only when a later post succeeds or the document is
  switched. Its Details button opens the kit's `Confirm` (danger tone) with
  the cause, the fix, the grouped findings, the whole gate report under
  "Gate report" and OK. OK ends the notice, never the refusal. Its whole
  text stays in the Issues card, whose "Show refusal" opens the notice
  again. The `egui::Window` "Post refused" is gone.
- The generation progress overlay (`gen_overlay.rs`, deleted) is a kit
  `progress_action` row in a card with the kit's toast surface at the top
  centre of the view, with its "Cancel generation" button. A running
  import has a second row, "Importing <file>", with the seconds and a
  "Cancel import" button.
- Cancel import (`State::cancel_import`) drops the running import and the
  queued ones and writes "import of <file> cancelled - the document is
  unchanged". The worker thread is not stopped: it finishes in the
  background, and its result has no receiver, so nothing lands in the
  document and no history entry is written (the same law as a document
  switch, `abandon_imports`). This is how SolidCraft's file load treats a
  cancelled request: its result is discarded.
- A failed import (the importer's error, a refused linked import, a lost
  worker) keeps `State::import_failure`. It is a "failed" row of the Issues
  card ("Import of <file> failed: <reason>. The document is unchanged.",
  fix "Show details") until an import lands or the document is switched,
  and it opens the kit's `Confirm` (warning tone) with the file, the reason
  and OK, as SolidCraft's `show_refusal` does for a failed import. The
  status still says "import refused: <reason>".
- The update notice is a kit toast with a "Release notes" button and a
  close; the close hides it for this session. The ribbon pill is gone.
- A press on a notice is never a viewport pick: the notices' rects of the
  last frame are kept in egui's memory, and the viewport's pointer law
  reads them (`view_notices::covers`).

**Why.** The owner's decision of 6 Dec 2026: conform to SolidCraft in all
cases. The owner's feedback of 7 Dec 2026: a long import shows kit progress
with a Cancel that changes nothing in the document, and a failed import goes
to the Issues card and to the kit's error notice with the details and OK.
The Prime Directive: a refusal never times out and never hides, so the
refusal toast has no lifetime and no close (the stricter reading of the
issue), and its text is in the Issues card.

**Dropped.**
- A close on the refusal toast that hides only the toast: it would let a
  refusal leave the view; dropped for the stricter reading.
- A toast for the generation progress (`Lead::Spinner`): the issue names
  `progress_action`, and SolidCraft's own file-load row uses it.
- A cancel flag inside `ImportModel::within_in`: it is in `camcraft-app`
  and the geometry readers; a follow-up can stop the worker early. The
  document result is the same now.
- An activity sweep for a generation without a step count: the kit meter
  has none; it stays empty and the words give the step count.
- Kit text ids in `layout/kit_text.rs`: this change passes its words as
  plain text and asks no new kit id, so the one catalog is not touched.

**Gaps (proposals to SolidCraft).** The kit has no status bar component:
the chips stay as CamCraft's strip. The kit has no toast stack: CamCraft
stacks its toasts in one column itself.

**Cost to change.** The notices are in `egui_app/view_notices/`
(`progress_card.rs`, `toasts.rs`), `post_refusal.rs` and
`import_failure.rs`; the state is `State::post_refusal`,
`State::import_failure` and `State::cancel_import`.
