## #8305 - The sheet and the chuck tick read the block that comes in, and a large mesh error is said

**Decided.**

1. **The setup sheet has the block that is taken over.** A setup that takes over the stock keeps the copy that
   `CreateSetup` made, and that copy does not follow its source. The sheet printed the copy. It prints the block of the
   setup that the stock comes from now, by name. Where the carry is refused, the sheet is as before.
2. **The tick "Fit to the stock" of a new chuck reads the same block.** Where the carry is refused (a lathe), it reads
   the own copy, as before.
3. **A known mesh error over 0.1 mm is said.** In a stock that no operation cut yet, a known error is the allowance of
   the seat check. A jaw 0.3 mm in the stock, with an error of 0.5 mm, had only the general line of each imported
   fixture. A second warning names the error now. Up to 0.1 mm nothing changes. No verdict gets looser.

**Why.** The operator clamps by the sheet. The document knows which block comes in, so an old copy is a wrong number.

**Dropped.**

- The simulation, the turning radius, the work box of the read-back and the profile plane also read the own copy. They
  are not changed here: with a source that is smaller than the copy, they could accept a program that is refused today.
  So the line "incoming" of the sheet still starts from the copy when no setup before has an operation.
- An answer "I checked the seat" for a clamp between two blanks in one box stock. It would let a held program post.

**Cost to change later.** Small: one function for each reader, all over `setup_stock::effective_stock_*`.
