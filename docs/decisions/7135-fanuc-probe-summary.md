## #7135 - Fanuc-family probing: an end-of-program results summary

**What was decided.** In `assets/posts/fanuc.cps`, `haas.cps`,
`doosan-dnm.cps` and `mazak.cps`, each measure-only probe result (one per
probed axis of an operation with no offset to set) is kept, and the
program ends with a summary of its results - the port of the #7108
summary of `tormach.cps` and `linuxcnc.cps`:

1. After its deviation `#19n`, the result keeps its measured trip (the mean
   of its touches, section WCS, program unit) in `#(500+2r)` and its
   deviation in `#(501+2r)`, as the #7108 posts do. 250 results fit in
   `#500-#999`; a later one is dropped, and the summary says so.
2. Before the program's end word (`M30`), the program writes the summary
   as comment lines: `(SUMMARY OF <n> PROBE RESULT[S] - <MM|IN>)` and one
   line per result `(R<k> <operation> <axis> NOM <nominal> MEAS #<m>
   DEV #<m+1> TOL <tol> PASS)`. The line format is the #7108 one. A
   Fanuc-family comment shows its text as written - the control puts no
   `#n` value into a comment - so `MEAS #<m> DEV #<m+1>` names the
   variables that hold the values, and the operator reads them on the
   control's macro variable screen. `PASS` needs no run-time branch, as
   in #7108: the program reaches the end word only when no `#3000` alarm
   ended it, so every listed result passed.
3. The summary ends with `(RESULTS ARE NOT WRITTEN TO A FILE ON THIS
   CONTROL)`. No `probeLogFile` option is declared on this family (below).

A program without a measure-only result is byte-identical to before (no
golden of the app changes).

**Why.** The issue asks for the #7108 summary on the four Fanuc-family
posts. The family has no non-stopping display channel (#575: the
published custom macro B documentation gives an operator message only as
`#3000` - an alarm, which stops - or `#3006` - stop with a message; a
plain `( ... )` comment is not shown at run time). The summary is
therefore program text: the operator reads it in the program listing at
the end of the run, and the kept `#500..#999` values on the macro
variable screen. The values are written by the control's own macro
assignments when the program runs - the same runtime character as the
`#190..` deviations the posts already write; the post writes no value at
post time, in any pass. There is no preview interpreter on this family
to gate (no `#<_task>` equivalent exists in any of the four posts), and a
comment emits nothing anywhere at post time.

**Considered and dropped.**
- A summary before each tolerance stop (`#3000=1` / Mazak `#3000=21`),
  with `- PROGRAM STOPPED` and the failing result marked `FAIL`, as
  #7108 writes before its `M2`: dropped. On this family the stop is a
  one-line run-time test (`IF[..]THEN#3000=1`, `IF[..]GOTO` +
  `#3000=21`); a comment cannot be conditional, so a static
  `- PROGRAM STOPPED` / `FAIL` there would claim a stop that an
  in-tolerance run never makes. The stop text itself names the axis and
  the variables to check (`#3006=1(CHECK PROBE RESULT #190..)`), and the
  end summary is reached only by a run that alarmed nowhere.
- The `probeLogFile` option writing the summary to an external device
  (`POPEN` / `DPRNT` / `PCLOS`): dropped. The repository's record of the
  published custom macro B documentation (the #575 note in `fanuc.cps`,
  `RECOMMENDED.md`) names `DPRNT` / `POPEN` only as external I/O words;
  no word form is in the record (`PCLOS` appears nowhere), and a post
  never writes a word its manual does not list. The summary's no-file
  line carries the statement instead. Where a published manual later
  fixes the word forms, the option and its writes can be added without a
  change to the line format.
- The no-file statement in the program header, as the issue asks: the
  header is written before the stream says whether the program carries
  measure-only results, and an unconditional header line would change
  every program of the family (every app golden of the four dialects).
  The statement rides with the summary, which is written exactly when
  there are results.
- `MEAS` / `DEV` values in the line text: impossible. A Fanuc-family
  comment shows its text as written, and the post does not know the
  trips - they are measured on the control. The line names the variables
  that hold them.
- A Mazak summary riding the `#3000` message text: impossible. Mazak
  `#3000` numbers 1-20 show a fixed system message (#4344), so the
  family's probe alarms start at 21 and carry no summary text.

**Not confirmed on a control.** None of the four posts was run on a
control in this form. That a Fanuc-family control shows a `( ... )`
comment in its program listing and substitutes no value into it is read
from the published custom macro B documentation's comment convention,
not run. The kept base `#500` is fixed as in #7108; a Haas
`probeResultVar` set to 500 or above would overlap it - the option is
the user's own variable choice, the same trust the posts already place
in `#190..`.

**Cost to change later.** The line format is in one function per post
(`probeSummary`); the kept-value block base and size are two constants.
Adding the file option later touches only the summary functions.