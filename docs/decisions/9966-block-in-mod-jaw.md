## #9966 - A block that is drawn in a jaw of a mod vise holds the post

**Decided:** The seat check reads each block of a setup against each mod vise jaw of that setup. Steel in steel over the contact tolerance (`held_stock::TOL`, 0.02 mm) is a hold of the kind `fixture_in_a_jaw`. The text names the block, the jaw and the depth. The word "the part hangs" does not cover it, and no seat step moves the block: only the user knows where it stands on the machine.

**Why:** The block cannot stand where it is drawn. The operator puts it against the jaw, nearer to the cut, and each fixture check read it in the wrong place.

**The choices:**

- **The steel, not the drawn solid.** A jaw is two boxes, the body and the insert, each with its own width and height. The drawn solid takes the wider one for both. A block can stand beside a narrow insert, so the law does not hold it there.
- **The real pose.** The test is the separating axis test for two boxes. A turned or tilted block is read as it stands. The box round it would hold a block that is clear by its corner.
- **No stock is read.** The law comes before the stock in the two paths. Thus a stock in two pieces, or no stock, does not hide the block.
- **The depth is the distance to move.** It is the shortest straight move after which the block is in no part of the jaw. Out of the insert alone a block can come into the body behind it. The way down does not count: the jaw stands on the plate.
- **An imported shape is said, not held.** A user can import a jaw that is cut for the block over the built-in one. The jaw then keeps its old sizes, and they say nothing of the cut. Where the boxes round the two real shapes meet, the post gives a warning that nothing checked the pair. An imported fixture has the same answer now. A hold by the old sizes refused a right job.
- **The same answer at a vise with no stock, and at a tilted one** (the merge with #10009). `seat_check_in_a_jaw` reads the sizes too. A block, a vise or a soft jaw with an imported shape is not held there by its old sizes. The box round the real shape is read in the frame of the vise: against the jaws where the vise has its own shape, else against the box round the vise or the soft jaw. Where they meet, the post gives the warning. Main held such a block by its old sizes, and it said nothing of a shape that is larger than them. The seat of a vise that holds the stock, and the bed rule, still read the old sizes: this change does not touch them.
- **An imported shape takes away its own sizes only** (the review of that merge). A block and a soft jaw that have their sizes are read against each other, also when the vise has an imported shape: steel in steel holds the post. They are read in the frame of the soft jaw, from its face or from the wall of its nest, and no size of the vise is used. The old opening of the vise can miss a soft jaw that stands in its real shape. So an imported vise is asked for each soft jaw that no other vise has between its jaws. A block behind the soft jaw has no hold there: only the shape of the vise is behind it, and the box of that shape gives the warning.
- **Parallels have the same answers** (the merge with #10057). "Has it another shape?" is asked of the pair, before its two bars are read as two blocks: one bar never has the mesh of the pair. A pair with its own shape is read bar by bar, also in a soft jaw of an imported vise. A pair with an imported shape is one piece, by the box round it, and it is said one time. That box has the room between the bars in it, so the warning can come where only that room is at the steel.
- **The hold of a mod vise jaw comes after the seat**, also for a stock of the setup itself. The seat button takes the first hold of a fixture. With the hold of the jaw first, it refused a block that has a seat. The hold of the jaw stays after the seat.
- **Each jaw, also of a spare pair.** The law does not ask if the vise has the stock.
- **A file of its own, on `main`.** It does not wait for #9721. The block reader of #9721 is for the plan of a plain vise, with a grip step and a bed. A mod jaw has neither.

**Dropped:** a hold for an imported shape with the way out in its text (the user deletes the jaw and adds the same steel again, and then nothing reads it); the use of `block_spans` and `block_across_within` of #9721 (that PR is in rework, and its across span is not exact for a tilted block); a test of the two meshes against each other (it gives no depth in mm, and it reads the drawn envelope).

**Not in this change:** parallels, step blocks and clamps in a mod vise jaw.

**Cost to change later:** low. The law is one file, `crates/app/src/seat_check_mod_jaw.rs`, with one call in each of the two paths (own stock, taken-over stock).
