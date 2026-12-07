# 5958: confirm prompts on the kit Confirm

Decision taken unattended (owner decision of 6 Dec 2026: CamCraft conforms to SolidCraft).

Chosen: the unsaved, overwrite, STEP unit and DXF unit prompts draw through the kit `Confirm`, with only CamCraft's message inside. The kit's behaviour is taken as it is.

Deviations from the old prompts:
- Button order is the kit footer's: secondary left action, Cancel, primary on the right.
- Enter answers the primary. Overwrite: the primary is Save As, so Enter never overwrites. Unit prompts: Millimeters (before: Enter did nothing). The unit is still never guessed; the user presses a key.
- Escape and the close button are Cancel. A click on the backdrop no longer cancels (the kit modal does not close on it).
- The kit close button's accessible name is the untranslated key `ui.close` at the pinned rev: a gap to report to SolidCraft.
- STEP unit questions queue (#3659); the next one is shown after the answered file's import has landed, so the fixture binding of one file never reaches the import of another.

Dropped: a local look-alike frame (no look-alike copy stays).
