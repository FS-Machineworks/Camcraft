## #8389 - The order of work of a free agent is in the skills and agent files

**Decided.** The full order is in one place: step 8 of the `agent-startup`
skill. Its new step 8c is the next review or audit from the list. It comes
after the ordered work, **Own blocked PRs first** and the red-main check, and
before a new issue. The heartbeat (step 11), the `work-issue` skill, the
`coor` skill and five agent files point to the list or to that step.

**Why.** The rule **Audit order** permits a free agent to take a review
itself, but the step lists that the agents follow did not name it. No agent
did it between 2026-12-22 21:00Z and 2026-12-23 11:20Z, with 27 PRs on the
list. The maintainer ordered the change on 2026-12-23 (#681).

**Also decided.**

- The red-main check stays before the list. The order does not name it, and
  its removal would loosen a rule.
- A dispatched worker does the issue that its brief names. Only a worker that
  picks its own work reads the list.
- The `--started` step of #8381 is in the `coor` skill now. It applies only
  when `coor digest --help` shows the option, so it is correct with 0.1.20.

**Dropped.** A copy of the full order in each agent file: copies go out of
date. A change of `AGENTS.md` or `docs/process/`: no text there disagrees
with the order (**Waiting is idle** already names the list).

**Cost to change later.** Low: text only. When the minimum `coor` version is
higher than 0.1.20, the help check of the `--started` step can go.
