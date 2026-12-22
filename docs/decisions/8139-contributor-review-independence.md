# 8139 - contributor review independence

## #8139 - the counted-review scan refuses a review of the PR author account and a review edited after the head push

**What was decided.** The rule **Label for a contributor's review**
(docs/process/pull-requests.md) now names three checks in one place: the
labeling agent is not the author agent of the PR body; the author account of
the review differs from the author account of the PR; and the review was not
edited after the push of the head. `count_pr` in `xtask` refuses the two
record cases (author account of the PR posted the record; record edited after
the head push), each with a pinning test. Four texts agree with
docs/process/review.md: `.claude/skills/coor/SKILL.md` (no order asks or
permits a label), `.claude/agents/PR-reviewer.md` step 7 and the scan
description, `.claude/skills/issue-claims/references/ownership.md` (reviewer
records of each account count; the collaborator list decides labels only),
and the scan list of `.claude/skills/review-prs/SKILL.md`.

**Why.** An outside author can post a review of their own PR with an invented
agent id, or edit an old review so that it names the new head. The scan
accepted both records (issue #8139, items 1 and 2). The coor sentence and the
four stale texts could be read as a permission to order labels, or as the
older rule that a contributor review does not count, which the maintainer's
order of 2026-12-10 superseded (issue #8139, items 3 and 4).

**Decisions taken unattended inside the issue.**

- The head push time has no direct GitHub field. Chosen: the commit date of
  the head commit (`committedDate` of the commit whose `oid` equals the
  `headRefOid`), a new field in the scan query, matched by oid and not by
  list order. Dropped: the PR `updatedAt` (it moves on every event, also a
  comment) and a REST push-event read (the scan is one GraphQL query per PR).
- When the head commit date is missing from the fetched commits, the
  edit-after-push check is skipped and the editor checks decide. Dropped:
  refusing the whole PR on missing evidence (one odd record would empty the
  scan result for that PR).
- The author-account refusal applies to every record path, also to a legacy
  record without an `Agent:` line: the PR author account produces no counted
  record at all.
- The ownership guard keeps its collaborator reads: they decide who may set a
  label, which the rules keep with collaborators only.

**Cost to change later.** Dropping either refusal re-opens the two forgery
cases. The new `ReadyPr` field is additive; no stored data changes.