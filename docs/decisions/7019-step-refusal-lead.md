## #7019 - Lead a STEP solid refusal with its readings and the recovery advice

**Decided:** When an import reason contains the kernel's "<N> of <M> solid item(s) refused", the notice and the Issues-card row lead with one sentence: the count, the gap and the bound, in mm. The next line is constant advice: export a fresh STEP, because an STL keeps no exact surfaces. The whole reason stays in the notice, unchanged, under a "Kernel diagnostic" section that starts closed. Every other import failure looks exactly as it did before. The code is in `crates/ui/src/egui_app/import_failure/lead.rs`.

**Which numbers.** Only the first refused item's text is read.
- If that text has "validation failed: ", the gap and bound come from the one "(offset=<g>, tolerance=<t>)" pair after the last such marker. That line is the kernel check that refused the source. The earlier "before healing" and "after healing" readings are not read.
- Otherwise they come from record.rs's "The source endpoint gap is <g> mm, above the <t> mm limit" or "a vertex sits <g> mm off its edges (limit <t> mm;".
- No pair, two different pairs, or a number that is not finite and positive gives the count only. The lead never shows a guessed number.
- With several refused items, the lead says the numbers belong to the first item.

**Words.** The kernel line's bound is the edge tolerance of that check, so the lead says "tolerance". The record.rs bound is the file's vertex gap limit (VertexGapLimit), so the lead says "limit".

**Why:** The issue asks for a message change only. The importer's text already carries every number, and the UI is the one place that shows it.

**Dropped:**
- Structured refusal fields carried through KernelError, StepError and CommandError. That is a wider change across three crates for a message-only issue.
- Changing the kernel text. Other tests and tools match it word for word.

**Cost to change later:** If the kernel wording changes, the lead falls back to the count only, or to the plain reason. The unit tests in lead.rs and the end-to-end pin in `tests/view_notices/step_refusal.rs` show such drift. Moving to structured fields later would replace lead.rs without touching the notice layout.

**Seen, not changed:** The geometry layer adds " - re-export the model, or import an STL" to the end of the reason. The new advice line says what an STL loses. Changing that suffix is outside this issue.
