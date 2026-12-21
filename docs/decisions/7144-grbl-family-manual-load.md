## #7144 - grblHAL and FluidNC: stops for a hand-loaded tool

**What was decided.**

- `assets/posts/grblhal.cps` and `assets/posts/fluidnc.cps` declare
  `manualLoadTools = true` and write the stops of `linuxcnc.cps`: Z up,
  `M5`, `(MSG, LOAD T<n> BY HAND - SET Z ZERO - <name>)`, `M0`, Z up again;
  and after the tool's last operation Z up,
  `(MSG, REMOVE T<n> BY HAND - <name>)`, `M0`. No `T<n> M6`. The program's
  first tool gets its load stop too.
- The message asks for the Z zero, because these two posts write no length
  offset (`G43` / `G43.1`). The name goes last: the FluidNC post cuts a
  comment at 79 characters, and the cut must not take the request.
- **One difference from the other posts.** On a machine that states no
  `safe_retract`, the lift is a `G0 Z` in the work offset. It is left out
  before the stop of the program's first tool, because that tool's Z zero is
  not set yet, and the move could go down. The lift after the stop stays.

**For the maintainers to confirm** (the conservative side is in the code):

1. *Grbl 1.1 (`grbl.cps`).* It also refuses a marked tool. The issue lists
   the posts that write `M6`, and it writes none, so it is left out. If it
   is included, it posts the same text as FluidNC in its M0 mode.
2. *FluidNC with "Tool change" on "T M6".* A hand-loaded tool is refused by
   name. The other option is the `LOAD` stop with `M0` between the `T<n> M6`
   tools; then the control still names the last M6 tool, and point 3 applies.
3. *grblHAL programs with hand-loaded and `M6` tools.* Refused by name, in
   both orders. The post never touches the length offset, so the offset of
   the last M6 tool stays active. A Z zero set by hand under it is right for
   that tool and wrong for the next M6 tool. Other options: write `G49`
   after the load stop (this breaks the rule of this post that it never
   removes an offset, and the zero still moves for a later M6 tool), or post
   the stops and rely on the operator.
4. *A program stop between two operations of one hand-loaded tool.* No
   second `LOAD` stop (#7127, point 5). For an unmarked tool these posts do
   ask again after a stop (#3445). The other option repeats the `LOAD`
   message and `M0`.
5. *The other posts of the issue's list* (haas, fanuc, doosan-dnm, mazak,
   sinumerik, sinumerik-810m, tinyg, carvera, heidenhain) keep the refusal
   of the engine. #7144 stays open for them.

**Why.** The refusal stopped any program with a marked tool, also on FluidNC
in its M0 mode, which never calls a changer.

**Not settled here: needs a machine.** Whether the control lets the operator
jog, probe or set the Z zero while the program waits at `M0`. The Grbl 1.1
wiki ("Jogging") accepts a jog command only in the Idle and Jog states. The
FluidNC post's existing `M0` tool change asks for the same thing.

**Cost to change later.** Each point is one condition in one script. No file
format or stream change.
