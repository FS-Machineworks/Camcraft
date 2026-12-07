# docs/decisions - 6048

## #6048 - refuse a 2D Pocket ring step below the posting lattice

**What was decided.** A 2D Pocket whose derived ring step falls below the
1 um posting lattice is refused by name in `PocketParams::validate`, before
any geometry is built. The floor is `MIN_STEP = 1e-3` mm, a module constant
in `crates/motion/src/machining2d/pocket.rs`. The door reads `tiling_step()`,
the one value both step sources feed, and guards the strategies that close
into rings marching inward: `Waterline`, `OffsetRings`, `Adaptive`, and
`Auto` (which resolves to rings on a round boundary). It refuses the
optimal-load step under `Adaptive` and `OffsetRings` and the stepover under
`Waterline` and `Auto`. `Zigzag` is deliberately out of scope: it lays
straight rows that do not converge, so the converging-ring defect of #5980
does not reach it.

**Why.** The posting lattice is real and 1 um: the CL stream snaps to it
(`crate::cl::moves::lattice` rounds at 1e6 per mm), every shipped post
formats lengths at three decimals (mm), and the CNC stream writes integer
microns. A ring step below 1 um therefore posts moves whose rounded
endpoints are the same word - zero-length motion the machine cannot
execute - which breaks the module contract that every returned path "posts
real motion" (`machining2d/mod.rs`). The defect is the converging ring
family of #5980. Measured on baseline `21ad8f02b` with a 0.4 um step (load
0.004 on a 0.1 mm tool): a 2.0 mm square posted 23,756 moves of which 2,856
round to the same word; the #5980 fuzz loop posted 362,048 moves of which
14,590 round to the same word over 2.57 km of feed. Refusing matches the
Prime Directive (correct, or visibly refused) and the parameter-door pattern
already in `validate`.

**What was considered and dropped.**

- *Clamp the step to 1 um instead of refusing.* Dropped: a clamp silently
  changes the cut geometry - the rings no longer sit at the load the
  operator chose - and would need its own coverage proof. Refusal is the
  honest outcome.
- *Warn and post anyway.* Dropped: the posted program still carries
  zero-word moves; a note does not make the output correct.
- *Guard `Zigzag` too.* Dropped: zigzag lays straight rows that do not
  converge, so #5980's explosive move count does not reach it. An existing
  rest-milling fixture also relies on a sub-lattice zigzag stepover. A
  zigzag stepover below the lattice is left as a separate concern.
- *Add a waterline pass budget in this PR.* Dropped as out of scope:
  `waterline_passes` has no pass budget, so a legal-but-huge span is
  unbounded. That is a separate hole; it gets its own follow-up issue.
- *Rest-milling and 3-D copies of `tiling_step`.* Left: this issue is the
  2D Pocket door. The 3-D ladder and rest paths validate their own steps.
- *UI edit-time hint and the `sane.rs` stamp.* Left: the refusal surfaces
  at command creation, because the command layer re-validates.

**What it would cost to change later.** The door is one constant and one
`if` in `validate`, scoped by a `matches!` over the ring strategies.
Lowering or removing `MIN_STEP` re-opens the zero-word post; raising it
would refuse steps that post correctly; adding `Zigzag` to the `matches!`
would extend the door to rows. The pinning tests in
`crates/motion/tests/machining2d/tiny_step.rs` name both refusal wordings
and a legal counter-case, so the bound is guarded.