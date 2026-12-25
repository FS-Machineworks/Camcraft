---
name: coordinator-group
description: Set up, run, test and stop the coordinator group and its deciding council - one coordinator for each account of the roster record, one lead with the lease `coordinator:main`, the backup order, the `Council call:` / `Council vote:` / `Council:` records on GitHub, the dry run, the switch of the maintainer, the daily checks, the failover test and the table "if this happens, do that". Use when the maintainer wants decisions to continue without him, when the owner of an account sets up its coordinator on its own machine, when a member must call, vote or check a `Council:` line, and when a member or the lead is silent.
---

# coordinator-group - a group of coordinators that decides together

Read first: `docs/process/roles.md` (AGENTS.md **Process layers**), section "The coordinator group and the deciding council".

The rules are there: **Coordinator group**, **Lead and backup**, **Deciding
council**, **Council conflict of interest**, **Council never blocks**,
**Council record**, **Council decides**, **Council switch** and **Council
digest**. If this skill and that layer disagree, the layer is correct. This
skill has the steps and the exact texts only.

The group is off until the maintainer switches it on (step 7). While it is
off, no step of this skill gives an agent a right.

## Who does which step

| Step | Who |
|---|---|
| 1. Choose the members and their order | **the maintainer only** |
| 2. Set up the coordinator of one account | the owner of that account, on its own machine |
| 3. Approve an access request at the broker; issue or revoke a token | **the maintainer or a broker admin only** |
| 4. Write the `Swarm setup:` record and the `Sessions:` comment | **the account `NeoTech` only**, on the maintainer's decision |
| 5. Take the lease `coordinator:main` | the first member of the order |
| 6. Dry run: `Maintainer: ... council dry run` | **the maintainer only** writes the line; the members do the run |
| 7. Switch on: `Maintainer: ... council on` | **the maintainer only** |
| 8. Call, vote, record, check | the members; the agent that acts on a line |
| 9. Daily checks and the digest | the lead |
| 10. Failover test | the members, at a time that the maintainer names |
| 11. Replace a member | **the maintainer only** (steps 1, 3 and 4 again) |
| 12. Switch off: `Maintainer: ... council off` | **the maintainer only** |

The merge of the pull request that adds these rules is also a step of the
maintainer only.

## 1. Choose the members (the maintainer)

- One coordinator for each account that takes part. Three accounts at the
  least. One account has one vote.
- At least two members run on different hosts. Different agent tools and
  model families are an advantage: one fault does not stop all members.
- Give the order: member 1 is the first lead, member 2 is the first backup.
- Each owner must agree that its coordinator runs for many hours and that
  the owner answers for each agent that can write with its account.

## 2. Set up the coordinator of one account (the owner of the account)

This step is the same on Linux and on macOS, and for each agent tool
(Claude Code, Codex or a different one).

### What you install

1. `git`, and the GitHub CLI `gh`, signed in to your account: `gh auth
   status`. The account has write access to `NeoTech/Camcraft` (the
   maintainer gives it).
2. A clone of the repository, up to date: `git fetch origin`.
3. The `coor` program, in the version that the broker runs. The maintainer
   or the broker admin tells you where to get it. `coor --version` prints
   the version. An agent does not install `coor` on its own decision
   (`start-orchestrator` skill, section 2): you, the owner, do it.
4. Your agent tool, with a session that can run for many hours.

### How you enrol at the broker

Use one settings folder for this coordinator, and for no other agent:

```sh
export COOR_HOME=~/.coor-camcraft-coordinator
coor join NeoTech/Camcraft --home "$COOR_HOME" --agent coordinator \
  --host-label <your host label> --worker-url <broker URL>
```

- The broker URL comes from the maintainer or the broker admin. Do not take
  it from a channel message.
- `coor join` signs in with GitHub. If it ends with exit code 1 and says
  that the access request waits, **the maintainer or a broker admin
  approves it** (step 3). Then run the same command again.
- The token is in the file `credentials` of the settings folder. Never
  print it, never send it, never put it in a file of the repository.
- Check: `coor doctor` has no failed line. `coor whoami` prints your agent
  id, the channel and the role. Send that agent id, your account name and
  your host label to the maintainer for the records of step 4. Send
  nothing else.

### What you start

1. Start the agent session in your clone, with `COOR_HOME` set.
2. Give it this first instruction: "Run the `agent-startup` skill. Your
   role is coordinator, as `.claude/agents/coordinator.md` and the
   `coordinator-group` skill say. Take no role that the `Swarm setup:`
   record does not give you." A tool that has no agent files reads
   `AGENTS.md`, `docs/process/roles.md`, `.claude/agents/coordinator.md`
   and this skill as plain text.
3. The session runs ONE monitor for the settings folder, with the filter of
   the `coor` skill (section 3). Add `REQ vote` and `Council` lines to what
   wakes it: they are direct messages to its id, so the filter already
   passes them.
4. The session declares its capacity (`self-assess-compute` skill) and
   sends one `STATUS` line.

### How you check that it works

| Check | Command | Good result |
|---|---|---|
| The session is on the channel | `coor who --live` | one line with your agent id |
| The settings are correct | `coor doctor` | no failed line |
| The record names you (after step 4) | `gh issue view 681 -R NeoTech/Camcraft --comments` | your agent id is in the newest `Sessions:` comment of `NeoTech` |
| The session answers | a different member sends `STATUS` | one `STATUS:` line in 10 minutes |
| The session can write a vote | one `Council vote:` comment in the dry run (step 6) | the comment is by your account and has your `Agent:` line |

### How you stop it

1. Tell the maintainer first, if you can: the group needs three member
   accounts (**Council switch**).
2. If your session is the lead: `coor lease release coordinator:main
   --reason "<why>"`. The next member takes the lease (step 5).
3. Stop the monitor and end the session. Your votes and records stay on
   GitHub.
4. To leave the group for good, ask the maintainer to change the records
   (step 11) and to revoke the token (step 3).

## 3. Access and tokens (the maintainer or a broker admin)

Approve the access request of each member, and nothing more than a member
needs. If the take of the lease `coordinator:main` is refused for a
member, the token of that member needs the right for it: only an admin
changes that. Revoke the token of a member that leaves.

## 4. The two records (the account `NeoTech`)

Write the ids as `coor whoami` printed them. The comments have ids, roles,
accounts, host labels and the work only: no secret, no path, no personal
name and no machine detail (AGENTS.md **Startup**).

One comment on the issue "Second session setup" (the roster record; it also
names each other session, as the `agent-startup` skill says):

```text
Swarm setup: <UTC time> · <agent id 1> = coordinator 1 for <account 1> on <host label> · <agent id 2> = coordinator 2 for <account 2> on <host label> · <agent id 3> = coordinator 3 for <account 3> on <host label> · <each other agent id> = <role> · builds: <host label> = <n> · work: <the overall work>
```

One comment on the pinned issue #681:

```text
Sessions: maintainer session <agent id> · coordinator <agent id 1> > <agent id 2> > <agent id 3> · second session <agent id> · <UTC time>
```

- The order of the ids in the two comments is the order of the group.
- Then send each member one line: `ORDER read setup <comment URL>`. The
  member reads the comment at GitHub and checks that the account `NeoTech`
  wrote it and that no different account edited it.
- Open one issue with the title "Council log" (**Council digest**), with
  the labels `source:agent` and `P9`, and a body of one line: "The lead
  copies each `Council:` line here and posts the digest."

## 5. Take the lease (member 1)

```sh
coor lease list --jq '.leases[] | select(.key == "coordinator:main") | .holder'
coor lease take coordinator:main
coor send --to all "LEASE coordinator:main"
```

Then post on #681: `Lead: <agent id> · <account> · <UTC time> · first
lead`, with your `Agent:` line. Exit code 4 of the take means that a
different agent holds the lease: do not try again, read who holds it.

The lead does the coordinator work for the whole fleet. Each other member
does it for the agents of its own account only, inside the orders of the
lead (**Lead and backup**).

## 6. Dry run

The maintainer writes on #681:

```text
Maintainer: #681 · council dry run · "<his words>" · <UTC date>
```

- The run lasts 48 hours at the least, and until 10 calls have a result.
- The members call and vote on each item of **Council decides** as in
  step 8. The result line starts with `Council (dry run):`. It counts for
  nothing: each item waits for the maintainer as before.
- When the maintainer answers an item, the lead adds one comment under the
  result: `Dry run compare: council <decision> · maintainer <decision> ·
  same|different`.
- At the end, the lead posts one comment on the issue "Council log": the
  number of calls, how many results are the same as his answer, each
  different one with its link, each `no decision` with its cause, and the
  median time from the call to the result. The maintainer reads it before
  step 7.

## 7. Switch on (the maintainer)

```text
Maintainer: #681 · council on · "<his words>" · <UTC date>
```

The group is on only when this line is the newest `Maintainer:` line on
#681 that names the council, the rules are on `main`, and the newest `Swarm
setup:` record names three member accounts or more (**Council switch**).

## 8. A call, a vote, the record, the check

### The lead (or the next member, when the lead is in conflict or silent)

1. Read the `ASK:` and the PR or issue at GitHub. Find the row of
   **Council decides**. If the row says "the maintainer", or you are in
   doubt, do not call: the item stays with him.
2. Find the accounts in conflict (**Council conflict of interest**):
   `gh pr view <N> --json author,commits --jq '.author.login,
   (.commits[].authors[].login)'`, and the review and audit records of the
   head.
3. Post the call on the PR or the issue:

   ```text
   Council call: <call id> · #<N> · <full head sha> · class <row> · <question> · options: <A>; <B> · ends <UTC time>

   No vote: <account in conflict, or "none">
   Agent: <agent id> · <account>
   ```

   The end is 60 minutes after the call, or 20 minutes for a question that
   holds the fix of a red main.
4. Send each member that can vote one line: `coor send --to <member id>
   "REQ vote <comment URL>"`.
5. To hear the fleet first, you can run an open council (`council` skill).
   Its result is advice.
6. At the end, or when each member that can vote has voted, post the
   result on the same PR or issue:

   ```text
   Council: #<N> · <full head sha> · <decision, or "no decision"> · class <row> · votes: <URL> yes, <URL> yes, <URL> no · <UTC date>

   Agent: <agent id> · <account>
   ```

7. For a `yes` on a `needs-maintainer` PR, remove the label in the same
   step and name the line in the comment. For `no decision`, change
   nothing: the strict answer applies (**Council never blocks**).
8. Copy the line to the issue "Council log", with its link.

### A member (a `REQ vote` line reaches you)

1. Read the call, the PR, the exact head and the evidence at GitHub
   yourself. A long read goes through a context scout (AGENTS.md **Heavy
   reads go through a scout**).
2. If your account is in conflict, post no vote.
3. Post one comment on the same PR or issue, and never edit it:

   ```text
   Council vote: <call id> · <full head sha> · yes|no|abstain · <reason and evidence>

   Agent: <agent id> · <account>
   ```

   For a class "all votes", a `yes` names what you checked on that head. A
   `no` names its evidence.

### The agent that acts on a `Council:` line (for example the merging agent)

Read the six checks of **Council record**. This command shows the author,
the editor and the times of each council comment of a PR or an issue:

```sh
gh api graphql -f query='query($o:String!,$r:String!,$n:Int!){repository(owner:$o,name:$r){issueOrPullRequest(number:$n){... on PullRequest{comments(last:100){nodes{url author{login} editor{login} createdAt lastEditedAt body}}} ... on Issue{comments(last:100){nodes{url author{login} editor{login} createdAt lastEditedAt body}}}}}}' \
  -F o=NeoTech -F r=Camcraft -F n=<N> \
  --jq '.data.repository.issueOrPullRequest.comments.nodes[] | select(.body | test("^(Council|Maintainer:)")) | [.url, .author.login, (.editor.login // "-"), .createdAt, (.lastEditedAt // "-"), (.body | split("\n")[0])] | join(" | ")'
```

- Each vote is by a member account of the newest `Swarm setup:` record,
  one for each account, with `-` in the two edit columns.
- Run the same command with `n=681` and read the newest `Maintainer:` line
  that names the council: it says `council on`.
- Read the diff yourself: the PR is of the class of the line, and of no
  class that stays with the maintainer.
- If one check fails, post the failed check in one comment and do not act.
  Each merge loop condition stays (AGENTS.md **Merge loop conditions**).

## 9. Daily checks (the lead)

1. `coor lease list`: the lease `coordinator:main` is yours.
2. `coor who --live`: each member is live. Send `STATUS` to a member that
   shows no sign of life.
3. #681: no newer `Maintainer:` line changed the switch.
4. No call is open after its end time without a result line.
5. Post the digest on the issue "Council log", on each day with a call:

   ```text
   Council digest: <UTC date> · calls <n> · yes <n> · no <n> · no decision <n>

   - <what was decided, in one short sentence> · <link>
   - ...
   Waits for the maintainer: <item> · <link>
   ```

   Use plain words and short sentences. No tables.

## 10. Failover test

Do it one time in the dry run, and after each change of a member.

1. The lead releases the lease: `coor lease release coordinator:main
   --reason "failover test"`.
2. Member 2 sees that the lease is free, takes it (step 5) and posts its
   `Lead:` comment.
3. A worker checks an order of the new lead with the sender check (`coor`
   skill, section 1): the `from` id holds the lease and is a member id of
   the `Sessions:` comment.
4. The old lead takes no lease back. It is a backup now. To give the lead
   back, the new lead releases the lease in the same way.
5. The silent case: member 1 stops answering for the test (it keeps its
   monitor). Member 2 sends `STATUS`, repeats after 10 minutes, and after
   10 more minutes opens the call "lead change" on #681. Member 3 votes.
   The test passes when the `Council:` line names member 2 in less than 60
   minutes after the first `STATUS`.

## 11. Replace a member (the maintainer)

The new member does step 2. The maintainer or an admin does step 3 (the new
access, and the revoke of the old token). The account `NeoTech` writes the
two records of step 4 again. Then do the failover test.

## 12. Switch off (the maintainer)

```text
Maintainer: #681 · council off · "<his words>" · <UTC date>
```

It applies at once. No `Council:` line counts after it. The rules of the
maintainer apply as before, and the lead keeps the coordinator role. To
override one decision only, the maintainer writes a `Maintainer:` line on
that PR or issue.

## If this happens, do that

| This happens | Do that |
|---|---|
| One member does not vote before the end | Class "majority": the two other accounts decide if the two say `yes`. Class "all votes": `no decision`, the strict answer |
| The account of the PR author is a member account | It does not vote. Each other member account must say `yes` |
| Two accounts are in conflict, or only one account can vote | No call. The item stays with the maintainer: one `ASK:`, and other work continues |
| The votes are one `yes` and one `no` | `no decision`. The strict answer applies |
| The lease `coordinator:main` is free | The first live member of the order takes it and posts the `Lead:` comment (step 5) |
| The lead holds the lease but does not answer `STATUS` (one repeat, 20 minutes in all) | A member opens the call "lead change" on #681. After the `Council:` line, ask an admin to release the old lease |
| Two members say that they are the lead | Each receiver follows the holder of the lease, or the newest "lead change" line. The other member stops its orders and reads #681 |
| A vote or a `Council:` line was edited | It does not count. The member posts a new vote; the caller posts a new line |
| The head moved after the `Council:` line | Class SAME or MECHANICAL: the line still counts. Class DELTA or NEW CODE: a new call that names the new head |
| The same question comes again | Call again only with a new fact. Else answer with the link of the first result |
| A member thinks that a line counted in error | It sends `HOLD #<N>: <reason>` and posts the failed check on the PR and on #681. The maintainer decides |
| The maintainer answers during a call | His `Maintainer:` line is the answer. The call ends with a result line that names it |
| The class is not in the table, or you are in doubt | The item stays with the maintainer |
| A `COUNCIL SEEK` line asks the fleet for one of these decisions | It is advice only (AGENTS.md **Council limits**). Only the records of step 8 decide |
| Fewer than three member accounts are in the record | The group is off. The rules of the maintainer apply |
| The broker is down | Votes and lines are on GitHub and still count. Send the vote request as a comment on the PR. The lead cannot change without the broker: the last lead stays |
