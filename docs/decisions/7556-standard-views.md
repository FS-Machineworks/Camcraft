## #7556 - Home goes home, a true isometric angle, and the turn-around button

**Decided:**

1. **One isometric angle everywhere.** `view_frame::ISO_YAW` (-45 degrees) and `ISO_PITCH`
   (atan(1/sqrt 2) = 35.26 degrees) replace the old -0.9 / 0.5 rad in `Camera::default`,
   `Camera::frame`, `ViewFrame::Mill.home()` and `actions::view_iso`. *Why:* Fit and a machine
   change land on the same angle as Isometric. If only `view_iso` moved, they would disagree.
   *Dropped:* changing only `view_iso`. Left as they were: the tool preview (`tool_model_view`,
   its own small view) and the seeded camera of the headless proof.
2. **Home is `actions::view_home`: isometric, then fit.** The compass Home called Fit, which kept
   the direction of the view. The Fit key and button stay `frame_all`.
3. **The turn-around button shows** (label "Turn around", the kit's own wording) and turns the
   view half a turn about the up axis, at the same height and distance. Two clicks are no change.
   It is camera state, as every other view move: no command, no undo.

**Not in this change:** the eased view changes of #7556 and their setting. They change how each
view command feels and add rows to Settings, so they are a change of their own. The issue stays
open for them.

**Cost to change later:** the angle is two constants, the button one label.
