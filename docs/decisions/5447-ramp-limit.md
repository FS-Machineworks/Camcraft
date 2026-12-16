## #5447 - A tool's maximum ramp angle, judged by verify

**Decided.** A tool may state its maximum ramp angle
(`ToolCatalog::max_ramp_deg`, ISO 13399's RMPX: above 0, at most 90
degrees). Verify gets a law, (d5) `ramp_limit`, beside the plunge depth law
(d3) and the thin-stock law (d4, #5681). It names each run of feed moves that goes down steeper than that angle while
stock stands under the cutter's flat: `Warning::RampTooSteep { at, deg,
limit_deg, mm }`, once for each run, at its deepest bite. The finding is
advisory, as `PlungeTooDeep` is (#3525): nothing gouges and nothing
collides, the risk is the tool, so it does not hold the post. A tool that
states no angle keeps the law silent, so every program and verdict is
unchanged until a tool states one.

**What the law reads.**
- The angle: a straight move's own slope (90 for a plunge); a helix's
  exact pitch angle from its radius and sweep (its chords run shorter than
  the arc and read steeper); a vertical arc's slope chord by chord. A
  vertical (G18, G19) arc is read chord by chord whatever its ends do: it
  can dip through stock and end level or higher (review of PR #5626). A
  descent within 0.05 degrees of the limit is the limit.
- The stock: under the flat only (the radius less the corner radius, less
  the gouge tolerance), at the tool's own profile height there. Stock under
  the corner or beside the side is side cutting, not ramping. A contiguous
  run of steep descending feeds is judged as one descent (review of PR
  #5626): each station along the run's steep segments reads the rest
  model's surface before the run's first move, capped at the run's start Z,
  as (d3) caps it. A descent cut into short feeds therefore cannot read
  clean, and a short chord of a longer descent is no longer read as a
  level pass; the re-read of the program ahead uses the same run and the
  same cap.
- The program ahead: the operations before this one in the setup cut too,
  so a conviction is re-read against their stock, as the rapid and plunge
  convictions are. It stands while the prior stands above the cutter by
  more than the gouge tolerance, and then names the smaller of its two
  depths. A prior that cannot be read leaves it as found, and so does a
  prior whose lattice (read one cell out) does not hold each in-stock
  point of the flat: the stock it does not hold is unknown, and unknown
  stock is the raw stock (review of PR #5626).
- The prior grid (takeover refresh of PR #5626 over #6260): the re-read
  reads the sure prior grid (`prior_reread::acquit_ramps`, next to
  `acquit_dives`), not the centre-sampled grid, so main's rule that a
  cell-centre sample is no proof of air holds for this law too. No sure
  grid: the findings stand. Cost: an entry whose flat runs on the edge of
  the earlier cut stays named (the cells there are only partly cut). A
  copy of the first part's pocket keeps 36 of its 66 findings; the pin
  now says that each finding of the copy is also one of the first's and
  no deeper, and fewer. Dropped: the centre grid for this one law. The
  finding is advisory, but that goes against #6260 and gives a reviewer
  two grid rules to check.
- The kinds: the area and boundary modes (pockets, slots, adaptive,
  contours, faces, bores and their entries). The kinds that go down by
  design (engrave, carve, cone, 3D finish and the multi-axis and turned
  families) and a move whose tool axis leans off the upright stand it down.
  A tilted 3+2 frame passes no angle.
- The stamp: the verdict is cached with the path, so the angle rides the
  operation's stamp (`stamp_tool`). Stating, changing or clearing it marks
  the tool's operations Stale until they are generated again. A tool that
  states no angle writes no bytes, so no saved cache moves.
- The file: a saved cache that holds a `ramp_too_steep` finding steps the
  project file to the conditional version 103 (`RAMP_LIMIT_PROJECT_VERSION`,
  the step above #7127's v102 and every earlier conditional step on main;
  the PR first took v96, then v98, then v102, and main's #5985 (v96),
  #5455 (v97), #4718 (v98), #6132 (v99), #6509 (v100), #5172 (v101) and
  #7127 (v102) took or passed those numbers, so the step moved to the next
  free number), and this build reads it natively. An older
  reader has no such warning tag; without the step it refused the whole
  file as unreadable JSON, with the step it refuses it by its version. The
  tool's `max_ramp_deg` key alone does not step the file: catalog keys are
  additive (#898), and an older reader skips them. Dropped: leaving the
  finding out of the saved cache (the finding would be lost on a reopen
  with no sign, against "Log diagnostics. Never hide them"). This is a
  breaking change to the file format (review of PR #5626).

**Considered and dropped.** Holding the post: a steep entry wears or
breaks a tool, it does not cut the part wrong, and a held post would make a
catalog angle a new way to stop a working program. Judging the whole
cutter disc: a bull nose's corner and an end mill's side cut beside any
descent, and the maker's angle is about the face under the tool. Judging
rapids: law (d) already owns a rapid into stock. Reading the angle from the
operation's own entry settings: the path is what the machine runs, and a
helix or ramp angle set in the operation is not the only way down (rest
entries, re-entries, plunges).

**Cost to change.** The law reads one optional number on the tool. Making
it hold the post is one line in `blocks_post`. Holder or insert data that
gives a different limit per diameter would replace the one number with a
lookup; the law's reading stays.
