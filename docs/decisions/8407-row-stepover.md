## #8407 - a Zigzag or Auto stepover is held to what the tip of the tool clears

**Decided:** The rows of Zigzag and Auto in 3D Pocket, Rotary Offset and
Multi-Axis Rough take at most two times the stepover of the rings of Waterline
(#8136): the flat at the tip (`Tool::face_width`), and 0.6 diameters for a
ball. A wider one is refused by name. Auto takes rings on a round outline only
where the stepover is in the limit of the rings for that tip; else it lays
rows. A square end mill keeps the diameter for rows and half of it for rings.

**Why:** A point between two rows is at most half a stepover from the nearer
one. At one diameter a 6 mm bull-nose with a 1 mm corner left ridges of most of
a millimetre, and a ball ridges near its radius. Auto read the reach of its
rings from the diameter. On a round outline a 6 mm ball at 2.5 mm thus took
rings that Waterline itself refuses.

**Dropped:**
- To refuse an Auto stepover between the two limits: rows clear that floor.
- A new field in `Pocket3DParams` for the tip: about 130 struct literals would
  change. The app gives the planner the strategy that it settled.
- A warning in place of the refusal: Waterline refuses the same fault.

**Moved readings:** A saved Zigzag over the limit, and a saved Auto over the
ring limit, of a tool with a shaped tip reads Stale one time (`stamp_8407`).

**Not covered:** The 2D Pocket reads the diameter for its rings and its rows.

**Change later:** low. One function has the limits (`operation::waterline_reach`).
