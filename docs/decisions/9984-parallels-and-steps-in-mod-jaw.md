## #9984 - Parallels and a step block in a jaw of a mod vise hold the post

**Decided:** The law of #9966 reads three kinds of steel now: a block, parallels and a step block. Parallels are read as two bars. A step block is read by its steps. The room between the bars and over a low step is no steel. The text names the steel, the jaw and the depth.

**Why:** The steel cannot stand where it is drawn. The operator puts it against the jaw, nearer to the cut, and each fixture check read it in the wrong place.

**The choices:**

- **The depth is the way out of all the steel out of all the jaw.** The first law took the deepest pair of one box in one box. With steel of more than one box that figure is too small: a step comes out of the insert into the body behind it. The user moves the steel by the figure and it is still in the jaw. The new figure is the shortest straight move after which nothing is in the jaw.
- **The way out is not down through the base.** The jaw stands on the plate. Without this rule, low steel got its own height as its depth.
- **The rule that holds did not change.** An accessory is held when one of its boxes is in one box of the jaw by more than the contact tolerance (`held_stock::TOL`). Thus the same blocks are held as before. Only the figure of a block that goes through the insert into the body, or of low steel, is larger.

**A figure of the issue that is not used:** the issue asks for "6.000 mm" for a bar of 6 mm that is all in the jaw. That is the thickness of the bar, not the move. With the pair at Y-24 the back of the bar is 10 mm behind the face, so the text says "10.000 mm".

**Dropped:** the box round the pair or round the step block (it holds a pair with a jaw between its bars, and a step block with its low step over the insert); one hold for each bar (two lines for one mistake).

**Not in this change:** a strap clamp, a soft jaw and a rotary subplate in a mod vise jaw.

**Cost to change later:** low. The law is one file, `crates/app/src/seat_check_mod_jaw.rs`.
