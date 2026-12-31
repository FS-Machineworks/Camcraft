## #9946 - The check of the materials reads the steps of the simulation too

**Decided**

- `stock_one_piece` finds the metal of a setup by the last cut before it, as before. Its rows come first and do not
  change. Beside that answer it asks three more readings, and each one can only add a row:
  - the last step of the program simulation, in the whole program, with the way that the simulation goes. It leaves
    out a torch, the mark of a center punch and a cut at the other copies of a pattern folder. It counts where the
    metal comes from a setup on the same machine: the simulation gives no body past a change of machine;
  - the last step in the program of one machine alone;
  - the last cut of any kind in the program of one machine alone.
- **Each reading is whole.** The setups of the other machines are taken out before the way is asked, and no two
  readings are mixed. A block that is a new one against the setup before it on that machine is a new one there, also
  where a setup of another machine stands between.
- A setup whose cut is no step, with all steps after it, is compared with the block of the first setup, as the
  simulation brings that one in. A setup without a cut keeps the first answer, where no
  cut takes metal from it: nothing in it goes through metal.
- The steps have a list that needs no paths (`stock_sim_steps`). A test compares it with the list of the simulation
  itself for each way that three setups can cut.
- Two setups can be compared with one now, so the material that ends one row can make another one. Such a material has
  no button. The line names each stock that needs it, one time, and says which other setup has the same stock.
- An own stock is offered only where it ends the row by all readings. Where no single one does, the line says to pick
  it for each setup.
- The lines of a probe and of a fixture on a picked block offer to take the part over only where that can be done, and
  where the metal that comes in then, by each reading, has the material of the setup before.
- A warning with no cut to stand at goes to the first cut of the piece, so a marked sheet with no material is in the
  report.

**What is not known is held, or has the answer of before**

| Not known | Answer |
|---|---|
| A setup states no material, and another one on the same metal does | the warning of #9632, by each of the answers |
| The simulation gives no body past a change of machine | the last cut and the last step on that machine; two materials hold |
| The simulation refuses the way (a turned part on a machine that is no mill, a lathe, a rotary program) | the last cut, as before |
| An operation has no path | the list needs none; the post names the operation |

**Why**

Nine jobs posted the numbers of one metal for a cut in another one, with no message: the check followed a torch or a
cut at the other copies, and the simulation brought the metal of the setup before that. Of 6,000 random jobs `main`
posted 55 such cuts, and now 0. No hold of `main` ended, and 9 right jobs are held.

**Known limits**

- A part that goes from one mill to a second one and comes back is held where the first mill cut another metal before.
  "Setup3 has its own stock" ends it. The program cannot know which part is in the vise.
- A probe on another machine than the setup with the pick is held "not known", also where its own block is right. That
  is so since #9854. To end a hold is a change of its own.

**Considered and dropped**

- One list for the check, the setup sheet and the check of the copied stocks. No measured job needs it.
- The steps of the simulation alone. The holds of #9854 for a torch between two cuts would go away.

**Cost to change later**

Small: the questions are in `stock_one_piece_metal`, one line each.
