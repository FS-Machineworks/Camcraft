## #5603 - Pin the 2D Contour half of the quarter-turned work frame

**What was decided.** The 2D Contour half of #5603 is pinned by a test only,
with no code change. On `main` 7ab366b6f the Contour on the walls of seven
pockets (D10 flat, work frame turned -90, +90 and 180 degrees about Z, and
-90 with the G54 off the world origin) gives the same verify findings as no
turn, for each lead (none, arc, tangential, linear, perpendicular), with
planar links and with links kept down at depth. With the exact quarter turn
of #5651 taken out, the same pin fails: the perpendicular lead kept down
reads 1 crossing at +90 and at 180. So #5651 fixed this half too.

The Bore pin of #5651 and the new Contour pin move together into the
submodule `crates/app/tests/wcs_rotation_carry/quarter_turn.rs` of the
existing `wcs_rotation_carry` test binary. The top-level file stood at 471
lines; it is now at 396 (the 400-line law), and no new test binary is made.

**Why.** The reporter's part is private and cannot be used. A made-up part
after the issue's own steps (120 x 80 x 40 block, seven pockets 10 deep, the
issue's quaternion as typed) shows the same failure on the code before
#5651, so the pin has teeth for the cause that the issue reported.

**Dropped.** A new top-level test file (testing.md: new tests join a
directory suite). Rim chains as the Contour source: a sharp-cornered pocket
rim is four open chains, so the pin picks the pocket floors, whose Contour
follows the walls.

**Cost to change later.** None: a test-only change.
