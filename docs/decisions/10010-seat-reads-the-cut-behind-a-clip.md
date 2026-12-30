## #10010 - A fit reads the cuts that stand behind an own stock in the same hold

**Decided**

- Setup2 can have its own stock in the same hold as Setup1, with nobody who picked it. It does not move the
  part, so a cut of Setup1 is in the part that Setup3 takes over. The fit of a vise and the seat check read
  that cut now. Before, they read the uncut block of Setup2, and the vise stood too low by what Setup1 took
  off.
- The way back to the first cut is the way of the simulation: `stock_sim::route` gives the setups, and
  `stock_sim::carry::entry` says how the stock enters each one. There is one function for it
  (`held_stock_begins`), and the walk of the simulation makes the body.
- An own stock that somebody picked stays a whole block, also when its setup is empty (#9854). The walk starts
  on that block, also when its first cut is in a later setup. A picked setup on another machine than the next
  cut is passed over: its part is in the vise of that machine.
- No cut goes with the part to another machine (#404): an own stock starts there, where that setup cuts and no
  setup before it cut on that machine. Back on a machine that cut before, the stock is not known: the same part
  can still be in the vise. The simulation refuses the whole program there, and the fit is refused for the same reason. The
  own stock of that setup, picked, ends it.
- Where the machine of the vise cut nothing before, the own block of the setup that the carry starts in lies there, with a
  cut in that setup or without. That is the answer of before. A block that was picked in a setup before it is not looked
  at (#9946): in a program of that machine alone the simulation starts at the own block too, and a pick counts only
  behind a cut.
- **No hold for steel in the stock ends, with one exception (the next point).** The gate of the taken-over stock asks the rest chain first, and its
  hold stands. Where the chain is clear, the body of the simulation is asked too, unless the block of the chain
  holds all of it. A body that cannot be read holds the post by name. The check of the uncut block stays for each
  fixture that no fit seats.
- **Steel that a fit seats** (a vise, a plate, a block, parallels, a jaw with a nest, a chuck) stands at the real
  stock, and that can be inside the uncut block. Its hold there ends only where the body of the simulation was read
  and is clear of it, by the judge of the gate. The kind of the steel is not enough.
- **An operation with no path yet** in the setup of the vise, or in a later one, is no reason for that hold: the seat
  check sizes the grid by the tools alone. While a cut before the vise has no path, the seat is not known. The note
  says so, alone, and no program is written until that path is there. The post reads the paths, as before.
  The same is said where that cut is before a picked block. A hold never goes without the note.
- **Another machine** asks the seat check again. The word of the user for a fixture that he looked at ends where the
  simulation does not bring the stock to that machine. The number that a project keeps for it did not change.
- **A picked own stock with no cut, and an empty setup with another block after it:** the fit, the seat check and the
  gate walk from the picked block. Before, they read the last empty block.
- The fit and the seat check read a clip on the grid of the simulation, which the smallest cutter of the program
  sizes. A stock with no clip before it keeps its numbers.
- A way that the simulation refuses leaves the stock unknown, and the post is held by name, also where a lower block
  after it would hide that.
- A right vise can be held by the chain, where Setup2 cuts or states another block. The line names the way
  out: let Setup2 take what Setup1 leaves behind, and set its stock to the one of Setup1 where it is larger.
- A new hole pattern, a stock corner and the floor of a V-Carve read the same body. What is saved does not move.
- A saved vise at the old height does not move. The seat check holds the post, says the distance, and "Seat
  on the stock" sets it right in one undo step.

- A setup that takes the part over on another machine and cuts nothing is no stop (#9181). The way asks the
  simulation, so it passes the same setups. A suppressed cut with a path on record stops the stock there.

**Why**

A cut 1 mm into the jaws posted without a word. The simulation had the right body all the time, so the
reader was wrong and not the model of the stock.

**Considered and dropped**

- To let the real body end a hold of the chain or of the uncut block. A strap in the air of a cut is held
  without need then. But each of these readers also holds steel that the other one misses, so the proof is a
  change of its own.
- A change of the rest chain, so that it goes through the clip. Each path and each stamp of such a job
  changes then, and the chain is on the safe side for a path: it reads more material, never less.
- To step over an unedited copy in `setup_stock::carried_origin_stock` only. A block that was set by hand, a
  probe or a cut in Setup2 gives the same fault, and the picked stock of #9854 would lose its own block.

**Cost to change later**

Small: the way is in one function with three stops. A new kind of setup change needs its line there.
