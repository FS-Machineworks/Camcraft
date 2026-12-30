## #9675, #9642 - Auto gives a side only when each contour of the drawing is closed

**What was decided.** By the order of the coordinator
(https://github.com/NeoTech/Camcraft/pull/9707#issuecomment-8210146152): Auto no
longer proves a side for an open outline. It asks.

1. The nesting of the closed chains gives the side of a chain. It knows closed
   chains only. So a drawing that has a contour that is not closed gives no Auto
   side to its closed chains. What the open contour looks like decides nothing, and
   neither does the size of the drawing.
2. "Closed" is what the program already calls closed: `outline_faults`, which reads
   the result of `chain()`. The refusal of a whole drawing or a layer (#9556, #9574)
   asks the same function. There is no new tolerance. An exact repeat of a line and a
   lone dot are no fault there, so they are none here.
3. The text names the layer of the open contour, its two ends and its gap, and how
   many more are open. Geometry that import could not chain is named first, then the
   contour whose own ends are nearest to each other. It gives the two ways out: close
   the gap, or choose the side. For a closed chain the sides are called Inside and
   Outside; Left and Right belong to an open chain.
4. A stated side is cut as before. An open run that is picked by itself is still the
   statement "cut on its line", as #1870 made it.
5. An operation that read the Auto side of such a drawing gets one more entry in its
   stamp. Its saved program reads Stale one time, does not post, and then asks.

**A laser ring.** A Laser Profile has no side for one chain, so it cannot be told the
side. One case has its answer in the picks: each open contour of the drawing is picked
by itself, and it stands fully inside the picked ring with no contact. A piece inside a
ring is no part of an outline round it, so the ring keeps its side. This is the plate
with slits. Each other ring asks, and its way out is the drawing.

**Why.** Round after round of review found a drawing in which an open contour passed the
proof that it is only a mark, and a hole or an island was cut on the wrong side without a
word. The last two were a drawing past the limit of steps of the proof, and a window with
one corner that is met. A set of lines that is an outline with gaps and a set of lines
that is not can be the same lines, so no proof can tell them apart.

**Replaced.** In `9574-broken-outline-side.md` the parts "The side (#9580)", "Centre marks
do not count", the drawing that is too large and the known limit no longer hold: items 1 to 3
above stand in their place. The rest of that file holds.

**Removed.** The proof and its limits: 15 modules of `sketch_chains` (`gate.rs`,
`surround.rs`, `cover.rs` and what they used) and their ten test files. The tests in
`crates/app/tests/` hold the jobs of the issues and of the reviews for 2D Contour, 2D
Chamfer, Plasma Profile and Laser Profile (`common/open_contours.rs`).

**What it changes for the user.** Jobs that post today will ask.

- A good drawing with centre marks, bend lines, dimensions, text drawn in lines, or a cut
  line beside the part asks for the side of each closed chain on Auto. #9675 and #9642
  wanted some of these to stay sure. That is given up.
- A profile with many holes needs a side on each chain, or a drawing without the lines.
- A laser part with holes and slits, or holes and bend lines, in one drawing has no way out
  but the drawing. A side for each chain of a Laser Profile would be a new setting in the
  project file and on the page; it is not in this change.
- `list_features` gives `nesting: null` and the reason in `nesting_error` for each closed
  chain of such a drawing.

**Considered and dropped.**

- One more condition for each drawing that a review found. The earlier heads did that, and the next review found the next one.
- Refuse only the chain that stands in or near the open contour. That is the proof again.
- Take open lines on another layer as marks. Nothing says that a layer holds marks.
- A question only when the open contour is picked too. The jobs of the reviews pick the
  closed ring alone.

**Known limit.** A contour that is lost in full leaves nothing open in the drawing. A hole
of it then reads as an outside, as each closed chain does that stands alone.

**Cost to change later.** Small. The rule is `unsure_role` in `operation/dxf_outline.rs`;
the laser case is `holds_the_picked_runs` in `operation/laser_sketch.rs`.
