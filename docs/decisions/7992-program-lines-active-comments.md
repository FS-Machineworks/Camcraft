## #7992 - the start/end-line guard refuses a comment that LinuxCNC runs

**Decided:** the guard of the `programStartLines` / `programEndLines` post
options (`crates/post/src/post/program_lines.rs`) refuses a line with a
`( ... )` comment whose text, with all its spaces and tabs removed and in
any case, starts with `PY,` or `ABORT,`. The refusal names the comment
(`comment that the control runs: (py,x=1)`). It applies to each post that
writes these options, as a start line and as an end line. The passive
comments of the LinuxCNC G-code overview (`MSG`, `DEBUG`, `PRINT`,
`LOGOPEN`, `LOGAPPEND`, `LOG`, `LOGCLOSE`, `PROBEOPEN`, `PROBECLOSE`) and
each other comment still pass.

**Why:** the third finding of the review of #7217 (review comment
4986169715) found that `(py,x=1)` passed and was written as it is. The
guard removes a comment before it reads the words, so the comment text
itself was never tested. Public sources:

- LinuxCNC remap manual, section "Executing Python statements from the
  interpreter": a `py,` hot comment runs its Python statement in the
  interpreter (https://linuxcnc.org/docs/html/remap/remap.html).
- The same manual, section "Error handling": `(abort, <message>)` stops the
  current program with the message. That ends the program in the middle of
  the start lines, which is the program flow that the guard already refuses
  for `M0`-`M2` and `M30`.
- LinuxCNC G-code overview, section "Comments": a comment is read for
  active comment syntax (https://linuxcnc.org/docs/html/gcode/overview.html).

The spaces are removed before the test, so `( py ,x)` or `(p y,x)` cannot
hide the word. Refusing too much is safe: a user can type a comment that
does not start with these words.

**Not changed, already on `main`:** findings 1 and 2 of the same review
(`G28`, `G30`, `G53`, `G10`, `G40`-`G42`, `G80`-`G89`, `M0`-`M2`, `M30`,
`M98`, `M99`, and text after `;`). Commits `b3968f2b93` and `0a7a1a7d07` of
#7217 made the guard an allow-list of words and refuse text after `;`.
`crates/post/tests/script_dialects/program_start_end_lines.rs` pins each of
these words and `M8 ; G0 X0`. A `;py,` hot comment is refused by the same
rule, because text follows the `;`.

**Dropped:** an allow-list of comment words (a plain text comment such as
`(LOAD THE VISE)` is the usual use, and it must pass); refusing each
comment with a comma (`(COPY, NOTE)` is passive); refusing the `LOG` and
`PROBE` file comments (the review keeps them; they write a file and do not
move the machine or run code).

**Cost to change later:** one regular expression in `program_lines.rs` and
the cases of `start_and_end_lines_refuse_a_comment_that_linuxcnc_runs`.
