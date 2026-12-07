## #2108 - rest Adaptive: a sharp corner and a narrow neck stay refused, and the refusal says what to do

**What was decided.** Both shapes keep their refusal (option (a) for the
sharp corner, "keep the refusal" for the narrow neck). The refusal text of a
run that cannot hold the optimal load now names the two shapes that cause it
("a corner too sharp or a gap too narrow for this tool") and the remedies
("use a smaller tool or a larger corner radius, or choose Waterline or Offset
rings"). The place (X, Y, Z) stays in the error. The two pinning tests in
`crates/motion/tests/rest_adaptive/main.rs` now pin the shape words and the
remedies. Taken unattended (Autonomous always) on the maintainer session's
order to work the issue.

**Why.** The Prime Directive: the output is correct, or it is visibly
refused. A refusal with its place and a remedy is safe and the user can act
on it. The two other options change what the tool does to the stock:

- (b) Leave the corner rest standing with a note. Over the 2% coverage
  bound this hides more stock than the next finishing pass expects; that
  pass can then take a load that nobody planned. Under the bound, (b) is
  already the behaviour (`held_back` note), and it stays.
- (c) Cut the corner over the load up to a named cap. This breaks the
  measured load law of the planner (each pass at most the optimal load plus
  the 5% margin) and needs a new cap parameter with its own validation.
- A trochoidal plan for a narrow neck is a new algorithm with its own step
  law, entry and load proof (start from Otkur and Lazoglu 2007, Stori and
  Wright 2000). It is too large for this issue and gives nothing that a
  smaller tool does not already give.

The planner cannot yet tell a corner from a neck at the refusal site: both
reach the same `Fail::Load` (`adaptive/rest/pass.rs`). Thus the text names
the two causes, not one.

**Considered and dropped.** (b) and (c) for corners and the trochoidal neck
plan, for the reasons above. A shape tag on `Fail::Load` (corner or neck),
dropped: it needs new geometry at the refusal site (the width of the center
area at the point) and the text with both causes already tells the user what
to do.

**Cost to change later.** Small for the text (one `format!` and two test
assertions). To build (b) over the bound, (c) or the trochoidal neck: a new
issue, a new pass kind in `adaptive/rest/`, and the load, gouge and coverage
proofs that the existing passes have.
