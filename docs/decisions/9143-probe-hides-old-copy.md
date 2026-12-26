## #9143 - A setup that cuts nothing does not hide an old stock copy

**What was decided.** The rest chain goes through the setups that the program
simulation stops in, and through no others. An operation that the simulation
leaves out (a probe, a torch, a wire, a suppressed operation) is no stop.

- One that cut nothing is not in the chain.
- One that has a cut on record (a suppressed operation) stays while the chain
  reaches its cut. The post is held for that cut by name, as before (#110).
  When the chain ends after it, the chain goes past its setup.
- One that the simulation counts, but that gets no credit in the rest (an
  undercut head), stays a stop: it is one in the simulation and in the check of
  the old copies too.

**Why.** The check of the old copies and the simulation carried the real block
of 39.5 mm past the setup of the probe. The rest chain stopped there, met a
clip, and judged the next operation on its own old copy of 20 mm. The program
was posted with no message.

**Dropped.**

- To hold the old copy each time the two ways differ (the repair that #9119
  uses for a pattern folder with copy 1 off): it also holds the program that is
  right for the real block. In #9119 the simulation keeps the operation as a
  stop, so the two ways do differ there. Here only the rest chain was wrong.
- To leave out only the probe: a suppressed operation gives the same result.
- To leave out each suppressed operation: the hold of #110 reads its cut in
  the chain.

**Saved projects.** The stamp has the digest of this chain. An operation behind
a setup that cuts nothing reads Stale one time when its chain is another one
now. Generate the program again. No other stamp changes.

**Cost to change later.** Low: `rest/steps.rs`, and `chain_of` in
`rest/across.rs`.
