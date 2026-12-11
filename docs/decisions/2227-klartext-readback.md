## #2227 - read-back reads HEIDENHAIN Klartext programs

### The read-back takes the reader from its input
- **Decided:** `readback::CheckInput` has a field `klartext: Option<&KlartextOptions>`. `Some`
  reads the program with the Klartext reader; `None` keeps the RS-274 / ISO 6983 reader with
  `options`. The caller (the export gate of #5764 / #5859) states the dialect; read-back does not
  guess it from the text.
- **Why:** a guess from the text can read a program with the wrong reader. The caller knows the
  post it ran.
- **Dropped:** a dialect flag inside `ParseOptions` (the RS-274 options do not apply to Klartext);
  a second entry point `check_klartext` (two entry points drift).
- **Cost to change:** one field; every `CheckInput` is built in one test helper today.

### `M140 MB MAX` is a machine-frame retract
- **Decided:** the read-back trace marks a rapid on an `M140 MB MAX` line as a machine-frame rapid,
  as a `G28` / `G53` rapid is in RS-274: no rule judges it, the next move has an unknown start,
  and Z is unknown (at the machine's reference height) until a block states it. When the caller
  states no traverse end, read-back gives the reader `READBACK_TRAVERSE_END_Z` (100 m), a Z that
  no rule uses. `M140 MB <distance>` stays an ordinary work-frame rapid.
- **Why:** the end of the traverse range is a machine position. Its work-frame Z depends on the
  preset and the tool length, which the program does not state. The plain reader keeps its
  refusal without `tool_axis_max_z`: a simulation must not show a guessed height.
- **Dropped:** reading the Z from the machine file (machine frame, not work frame, without the
  preset); refusing every program that retracts with `M140 MB MAX` (the built-in post writes it
  at each tool change).
- **Cost to change:** a caller that knows the work-frame traverse end passes it in
  `KlartextOptions::tool_axis_max_z`; the trace still treats the retract as machine frame.

### Klartext words are read by Klartext rules
- **Decided:** the known-axis walk reads a Klartext line by its words: only the absolute `X`, `Y`,
  `Z` words of an `L`, `C`, `CR` or `CT` block state an axis. `IX`/`IY`/`IZ`, `LP`, `CP`, `CC`,
  `TOOL CALL ... Z`, `BLK FORM` and cycle parameters state none. The unit is the word of
  `BEGIN PGM`.
- **Why:** the RS-274 scan reads any `X`, `Y` or `Z` letter: it read `FMAX` and `MB MAX` as an X
  word and the tool axis of `TOOL CALL 1 Z` as a Z word. A wrong "known" axis can pass a rapid
  that read-back cannot place. Fewer known axes give "not checked", never a false pass.
- **Dropped:** treating polar `LP` / `CP` ends as known from the pole (the pole can be
  incremental or implicit; not needed by the built-in post, which writes `CP` only as a helix).
- **Cost to change:** one function, `klartext_written_axes`.

### A Klartext cycle call is held to the planned cycle kind
- **Decided:** a move on a `CYCL CALL` or `M99` line carries the last `CYCL DEF` number of 200 or
  above. Drill and spot: 200 or 203. Peck: 203 or 205. Deep: 200, 203 or 205. Rigid tap: 207, or
  206 (a floating holder, as the post writes it with `TappingMode` floating). Floating tap: 206.
  Bore, back-bore, ream and fine bore: no Klartext cycle (the reader reads none). Cycle 206 taps in
  the spindle direction, so a planned right-hand tap with 206 needs M3; cycle 207 turns the spindle
  itself and is right-hand for a positive Q239 (the reader refuses a negative one), so its
  spindle word is not judged.
- **Why:** the depth signs, clearances, peck and dwell of each cycle are already the reader's
  (Q201 negative from the surface Q203, Q200 set-up clearance above it, Q204 second clearance,
  Q202 plunging depth, Q211 dwell); the hole bottom and the column are judged by plan-match as for
  RS-274. Only the kind of cycle was not compared.
- **Dropped:** comparing the peck count (plan-match judges a hole by its column and lowest Z for
  every dialect).
- **Cost to change:** one table, `klartext_cycles`.

### TOOL CALL n states length offset n
- **Decided:** the Klartext reader sets the section's length offset to the tool number of
  `TOOL CALL n`. A named tool (`TOOL CALL "NAME"`) states no number and no length offset.
- **Why:** the control takes the tool length from tool table row n at the call; there is no
  separate H word. Without it, plan-match left the length offset "not checked" on every Klartext
  program.
- **Dropped:** none.
- **Cost to change:** one line in `blocks.rs`.

### The sweep runs in the app suites, on the catalog
- **Decided:** each milling catalog case is mounted on the qualified Picomax with the Klartext
  post, regenerated and posted. A posted program must read back whole and pass `readable`,
  `plan-match` and `coverage`; a case that the post refuses must be listed with a part of its
  refusal text. The plan comes from each operation's cached CL path, in the WCS frame; clearance
  and retract are the highest planned rapid; no stock is stated (`rapid-in-stock` is not judged
  in the sweep; it is judged in the gcode read-back suite).
- **Why:** a test needs the post and the plan of the same job: only the app has both. The post
  golden inputs are post streams, not CL paths, so they cannot plan.
- **Dropped:** adding Klartext to the byte-exact conformance goldens (the Picomax needs a named
  control release and a manual change procedure that the generic stream does not carry; see the
  exclusion note in `conformance.rs`).
- **Cost to change:** one table (`REFUSED`) per case outcome.
