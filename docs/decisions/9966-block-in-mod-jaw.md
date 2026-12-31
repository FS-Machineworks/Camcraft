## #9966 - A block that is drawn in a jaw of a mod vise holds the post

**Decided:** The seat check reads each block of a setup against each mod vise jaw of that setup. Steel in steel over the contact tolerance (`held_stock::TOL`, 0.02 mm) is a hold of the kind `fixture_in_a_jaw`. The text names the block, the jaw and the depth. The word "the part hangs" does not cover it, and no seat step moves the block: only the user knows where it stands on the machine.

**Why:** The block cannot stand where it is drawn. The operator puts it against the jaw, nearer to the cut, and each fixture check read it in the wrong place.

**The choices for a mod vise jaw:**

- **The steel, not the drawn solid.** A jaw is two boxes, the body and the insert, each with its own width and height. The drawn solid takes the wider one for both. A block can stand beside a narrow insert, so the law does not hold it there.
- **The real pose.** The test is the separating axis test for two boxes. A turned or tilted block is read as it stands. The box round it would hold a block that is clear by its corner.
- **No stock is read.** The law comes before the stock in the two paths. Thus a stock in two pieces, or no stock, does not hide the block.
- **The depth is the distance to move.** It is the shortest straight move after which the block is in no part of the jaw. Out of the insert alone a block can come into the body behind it. The way down does not count: the jaw stands on the plate.
- **An imported shape is said, not held.** `main` has no hold there. A user can import a jaw that is cut for the block over the built-in one. The jaw then keeps its old sizes, and they say nothing of the cut. Where the boxes round the two real shapes meet, the post gives a warning that nothing checked the pair.
- **The hold comes after the seat**, also for a stock of the setup itself. The seat button takes the first hold of a fixture. With the hold of the jaw first, it refused a block that has a seat.
- **Each jaw, also of a spare pair.** The law does not ask if the vise has the stock.
- **A file of its own, on `main`.** It does not wait for #9721. The block reader of #9721 is for the plan of a plain vise, with a grip step and a bed. A mod jaw has neither.

**An imported block or pair at an empty or tilted vise** (the decisions https://github.com/NeoTech/Camcraft/pull/9983#issuecomment-8237113644, after a failed audit https://github.com/NeoTech/Camcraft/pull/9983#issuecomment-8245864395, and after a review https://github.com/NeoTech/Camcraft/pull/9983#issuecomment-8249737416). `main` reads a block there by its sizes, also under an imported shape (#10009). So it refuses a right job whose real block is clear.

- **The hold of `main` goes away only in a setup with exactly one vise** (`one_vise` in `seat_check_in_a_jaw.rs`). That vise and each soft jaw have the shape of their sizes, and each fixture has a shape that can be read. The vise that has the stock counts too. A mod vise jaw counts as a further vise: the decision does not name it, and this is the stricter reading.
- **In each other setup the check of `main` is all that runs**: the sizes, with no new hold and no new text. These are a second vise, an imported vise or soft jaw, a soft jaw that is not found at its jaw, and a fixture with no shape or with a point that is more than 1000 km away. Where a soft jaw stands on the machine is not known there, or it is not one place. Four rounds of review and one audit found jobs with a fault that `main` refuses and that an earlier head of this change posted.
- **In the setup with one vise the hold goes away only where all is clear**, by more than the contact tolerance:
  - the box round the real shape is in no other fixture. The box is in the own frame of the shape, so a turned block is not read wider than it is;
  - no two fixtures of the setup stand in each other. Such a setup cannot be made on a machine;
  - the rule of `main`, asked one more time with the box in place of the sizes, holds nothing.
- **Each soft jaw of the setup is found by both readers**, or the check of `main` is all that runs: `soft::in_the_jaws` finds it in the opening, and `off_its_jaw` finds it against its jaw. On the machine a soft jaw stands against the jaw of the vise. One that is drawn short of it, or into it, stands at another place than the drawing says, and other steel can be there. The audit found ten such jobs, with a plain fixture or a second soft jaw in the gap.
  - "Against" is: all four corners of its back are on the face of the jaw, within the contact tolerance, its body is before that jaw, and it meets the jaw along the vise and in height. A soft jaw that is turned, leans, or has its clamping face at the jaw is not against it.
  - "In the opening" is the rule of `main` for a soft jaw: its middle is between the jaws, and its height, counted up from its frame, meets that of the vise jaw. A soft jaw that is upside down has its frame on top. Where that is not under the top of the vise jaw, the rule of `main` does not find it, and the box of a block was not read against its place on the machine. A review found four such jobs, each with 0.030 to 0.039 mm of steel in steel.
  - So a soft jaw that only one of the two readers knows gives the answer and the words of `main`. That is each one that is higher or turned, and one that is upside down or on its side with its frame at or over the top of the vise jaw. A low one in these two poses is found by both, by its real corners, and it is read as an upright one. No reader learns a new place, and no new hold comes to the setups of `main`. That a block by its sizes in such a soft jaw posts on `main` is #10351.
  - Both are asked of each soft jaw of the setup, also of one that lies elsewhere on the table. It needs no rule for where the opening ends, and it only keeps a hold of `main`.
  - No soft jaw is read at a second place. In the tolerance the drawing and the machine still differ by up to 0.02 mm. That is added to the depth of the soft jaw in a plain fixture or in a second soft jaw, so two touches do not make 0.04 mm of steel in steel.
- **The hold stays on the vise that had it, and its text names the real place.** Where the piece that the old sizes hold is clear, and a different piece of the setup is in another fixture, the hold names that second piece.
- **Where the sizes hold nothing**, no hold is made. If the box of the imported piece is in a jaw or in a soft jaw, the post says that nothing checked the two. `main` says nothing there.
- **Parallels have the same answers.** "Has it another shape?" is asked of the pair, before its two bars are read as two blocks: one bar never has the mesh of the pair. A pair with an imported shape is one piece, by the box round it. That box has the room between the bars in it.

**What is read in a setup with one vise** (`seat_check_by_a_box.rs`). "Parts" are the boxes of the steel by the sizes. "Box" is the box round the shape, in its own frame.

| Pair | Read by | How |
|---|---|---|
| Block or pair - vise | `in_a_box`, `by_the_old_rule` | box against parts |
| Block or pair - soft jaw | `in_a_box`, `by_the_old_rule` | box against the soft jaw with its nest |
| Block or pair - each other fixture | `in_a_box` | box against box |
| Soft jaw - its vise | `in_each_other` | box against parts |
| Soft jaw - soft jaw or plain fixture | `in_each_other` | box against box |
| Plain fixture - vise, or another plain fixture | `in_each_other` | box against parts or box |

**The price.** Right jobs stay refused, each of them refused on `main` as well:

- each right job with two vises, with an imported vise or an imported soft jaw, with a soft jaw that is not found at its jaw (drawn short or too deep, or upside down or on its side and not low), or with a mod vise jaw in the setup. The user moves the piece, draws the soft jaw upright against its jaw, or makes the piece by its sizes in CamCraft. #10234 (0.36.0) is for these;
- with one vise: a block in the open room of a plain fixture or under a clamp, and a fixture in the open room of a plain fixture or in the nest of a soft jaw. A box is not the shape.

**What still has no rule, as on `main`:** where the sizes hold nothing, no rule reads a block in a second block, in a plain fixture, in a step block or in a clamp; an imported block in the bed or in the screw housing (the bed rule reads the old sizes); two fixtures in each other. The seat of a vise that holds the stock still reads the old sizes of an imported shape.

**Dropped:**

- a soft jaw found by its box in `soft::in_the_jaws`. It closes the four jobs too, but that function is also read where the check of `main` runs, so it can make new holds there (#10351);
- a soft jaw read at two places, as it is drawn and against the jaw. It was found only where the drawn one met its jaw, so one that was drawn short was read only as drawn;
- the code that looks for one place of a soft jaw at several vises. It is on the branch `wip/9966-places-at-many-vises` of the fork `mkinney/Camcraft`;
- a hold for an imported shape at a mod vise jaw. `main` has none. The user deletes the jaw and adds the same steel again, and then nothing reads it;
- a warning in place of the hold of `main` at an empty vise. Jobs with a real overlap then posted;
- a test of the two meshes against each other. It gives no depth in mm, and it reads a soft jaw only as it is drawn;
- `block_spans` and `block_across_within` of #9721. That PR is in rework, and its across span is not exact for a tilted block.

**Not in this change:** parallels, step blocks and clamps in a mod vise jaw (#9984).

**Cost to change later:** low. The law is one file, `crates/app/src/seat_check_mod_jaw.rs`, with one call in each of the two paths (own stock, taken-over stock). `one_vise` is the one place that says where the box is read.
