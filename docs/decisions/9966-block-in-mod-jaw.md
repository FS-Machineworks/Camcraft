## #9966 - A block that is drawn in a jaw of a mod vise holds the post

**Decided:** The seat check reads each block of a setup against each mod vise jaw of that setup. Steel in steel over the contact tolerance (`held_stock::TOL`, 0.02 mm) is a hold of the kind `fixture_in_a_jaw`. The text names the block, the jaw and the depth. The word "the part hangs" does not cover it, and no seat step moves the block: only the user knows where it stands on the machine.

**Why:** The block cannot stand where it is drawn. The operator puts it against the jaw, nearer to the cut, and each fixture check read it in the wrong place.

**The choices:**

- **The steel, not the drawn solid.** A jaw is two boxes, the body and the insert, each with its own width and height. The drawn solid takes the wider one for both. A block can stand beside a narrow insert, so the law does not hold it there.
- **The real pose.** The test is the separating axis test for two boxes. A turned or tilted block is read as it stands. The box round it would hold a block that is clear by its corner.
- **The depth is the shortest way out.** For the block of the issue it is the distance across the jaw. For a block that overlaps the end of a jaw by less, it is that distance.
- **Each jaw, also of a spare pair.** The law does not ask if the vise has the stock.
- **A file of its own, on `main`.** It does not wait for #9721. The block reader of #9721 is for the plan of a plain vise, with a grip step and a bed. A mod jaw has neither.

**Dropped:** the use of `block_spans` and `block_across_within` of #9721 (that PR is in rework, and its across span is not exact for a tilted block); a test of the two meshes against each other (it gives no depth in mm, and it reads the drawn envelope).

**Not in this change:** parallels, step blocks and clamps in a mod vise jaw.

**Cost to change later:** low. The law is one file, `crates/app/src/seat_check_mod_jaw.rs`, with one call in each of the two paths (own stock, taken-over stock).
