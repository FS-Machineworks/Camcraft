## #8682 - The sheet and the chuck tick read the block that comes in, and a large mesh error is said

**Decided.**

1. **The setup sheet has the block that comes in, in the frame of its own setup.** A setup that takes over the stock
   keeps the copy that `CreateSetup` made, and that copy does not follow its source. The sheet printed the copy. It
   prints one box now, and each number is in the frame of the setup of the sheet, as PART ALIGNMENT says. The box is
   that of `setup_stock::incoming`. Where that is not known, or where the simulation would start from the old copy
   (#8681), it is the box of the uncut block (`setup_stock::effective_stock_aabb`), and the line says "uncut". The
   source setup is named only as the origin of the block. A block that leans has no square box there: the sheet says
   that the box is the room that it takes. Where the carry is refused, the sheet is as before.
2. **The tick "Fit to the stock" of a new chuck reads the same block.** Where the carry is refused (a lathe), it reads
   the own copy, as before.
3. **A known mesh error over 0.1 mm is said.** In a stock that no operation cut yet, a known error is the allowance of
   the seat check. A jaw 0.3 mm in the stock, with an error of 0.5 mm, had only the general line of each imported
   fixture. A second warning names the error now. Up to 0.1 mm nothing changes. No verdict gets looser.

**Why.** The operator clamps by the sheet. The document knows which block comes in, so an old copy is a wrong number.

**Dropped.**

- The simulation, the turning radius, the work box of the read-back and the profile plane also read the own copy. They
  are not changed here: with a source that is smaller than the copy, they could accept a program that is refused today.
- The block with its size and place in the frame of the source setup. In a setup that is turned by 90 degrees these
  are wrong numbers for the operator.
- An answer "I checked the seat" for a clamp between two blanks in one box stock. It would let a held program post.

**Cost to change later.** Small: one function for each reader, all over `setup_stock::effective_stock_*`.
