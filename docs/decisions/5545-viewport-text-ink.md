## #5545 - Text on the 3D view reads on the view's own ground

**What was decided.**
- The view ground follows the theme: the 3D pass clears to the table's `viewport` token, light in the light theme. So the issue's premise (a dark view under light-theme inks) holds only for the headless shell harness, whose stand-in view texture was a fixed dark colour. The harness texture now wears the live theme's `viewport` token and follows a theme switch. The light golden `egui_app_light.png` is already stale and is regenerated at the cut, so this change does not touch it.
- All text drawn on the view takes its ink from one set, `ground_ink::ViewportText` (`viewport_text_on`, `text_ink`): Clearance, Retract, Top, Bottom, the X, Y and Z axis letters and the corner hint. A role starts from the ink its line or mark already wears on that ground and is kept when it reads at 4.5:1 against the ground. Otherwise it is blended toward the better of white and black, in 1/64 steps, until it does. The dark house inks that pass are unchanged.
- A test walks every role for both built-in tables against their `viewport` token at `contrast::BODY` (4.5:1), tokens only.

**Why.** The measured failures on the real light ground were the Clearance grey (2.2:1, a dark-ground ink on both grounds), the Top label (3.7:1), Retract (4.4:1) and the Y axis letter (3.3:1). The lines they label need only 3:1, so the line inks stay as they were; only text is lifted.

**Considered and dropped.**
- Re-tuning the line inks: it would move toolpath and overlay pixels for a text-only problem.
- Making the 3D view dark in the light theme: it contradicts the theme's `viewport` token, #698 and the existing ground-follows-theme tests.
- The Bottom hue (red vs purple) from the issue: Bottom is the cut ink, red on both grounds on current main; nothing to change.

**Cost to change.** One function and one enum; a new text role is one `VIEWPORT_TEXT` entry and is then covered by the test.
