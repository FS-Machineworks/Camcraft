## #8015 - a Haas tapping cycle starts a stopped spindle for its own moves

**Decided.** A dialect fact, `Dialect::tap_starts_spindle` (true for Haas only), makes the
G-code reader run the moves of a `G84` tap (and of a `G74` tap where the dialect gives it)
with the spindle turning the tap's way when the program has the spindle stopped. Those
moves go in their own section with that direction. After the cycle block the spindle is
stopped again. The stopped-spindle checks (`camcraft-sim check` and the app's NC
simulation) read the section state. Because of that, neither check needed a change, and the
tap is no longer a `FAIL spindle`.

**Why.** The Haas Mill NGC Operator's Manual (G84) says that the control starts the spindle
for the tap, so the cycle does not cut with the spindle stopped. Both checks take the state
from the parser, so a change there fixes both, and the one rule cannot differ between the
two.

**Dropped.** (1) Not watching `G84` / `G74` moves in each check. That needs a flag on each
move in two crates, and it still models the program wrongly. (2) Naming the cycle moves
NOT JUDGED. The manual states the behaviour, so a measured PASS is the true answer.
(3) Keeping the spindle turning after the cycle. The manual states no state after the
cycle. Keeping it stopped is the safe side: a later cut with no spindle word stays a
finding.

**Cost to change.** One field in each dialect profile and one block in `execute_cycle`.
If a later source shows the Haas spindle keeps turning after the cycle, remove the restore
of the spindle state and change the pinning tests.
