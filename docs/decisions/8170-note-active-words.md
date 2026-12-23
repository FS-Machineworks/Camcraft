## #8170 - One active-comment rule for note() on every guarded post and for Explain

**What was decided.**

1. The PRELUDE (`crates/post/src/post/js_host.rs`) states the one rule,
   `ACTIVE_COMMENT`: a comment text that opens with `MSG`, `DEBUG`, `PRINT`,
   `LOGOPEN`, `LOGAPPEND`, `LOGCLOSE`, `LOG`, `PROBEOPEN`, `PROBECLOSE`,
   `ABORT`, `AXIS`, `PYRELOAD`, `PYRUN`, `PY` or `RPY`, in any case, with or
   without spaces between the letters, and then a word end. It is the
   linuxcnc list of #4152 plus `RPY`.
2. The nine posts of the issue (linuxcnc, tormach, tormach-lathe,
   tormach-plasma, grblhal, grbl, grbl-laser, fluidnc, mach3) keep their
   `note()` unchanged and set `var ACTIVE = ACTIVE_COMMENT;` in place of their
   own regex. Explain's `_EXPLAIN_ACTIVE` is the same rule.
3. tinyg keeps its own `msg` rule: it is not in the issue's table, and its
   control reads no LinuxCNC comment words.

**Why.** Ten copies of the list had drifted: only linuxcnc disabled
`pyreload` and the spaced keywords, and none disabled `RPY`. One rule in the
PRELUDE, which every script loads before its own text, makes the posts and
Explain agree and keeps the next word in one place. The change of each post
is one line for one line, so the over-limit `.cps` files do not grow.

**Considered and dropped.**

- **`PY` as a prefix of any word (no word end).** The issue's wording allows
  it ("any word"), and it would also disable `PYRAMID`. Dropped: the existing
  linuxcnc pin (`Python` posts as typed, #4152) and the plain-comment pin of
  this PR keep `\b`; `py,`, `pyrun,` and `pyreload` are all caught by name.
- **Changing each post's `note()` to call a PRELUDE function.** Dropped: the
  same rule with more lines changed; a user post copied from a shipped one
  keeps working either way.
- **Sharing the list with the start/end line guard of #8096
  (`program_lines.rs`).** That guard is Rust-side and not on `main` yet; it
  can read the same word list once it lands (open question on the PR).

**Cost to change later.** One word list in the PRELUDE. A post that needs a
different rule sets its own `ACTIVE` again.
