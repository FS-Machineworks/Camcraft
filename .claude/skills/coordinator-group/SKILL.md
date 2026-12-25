---
name: coordinator-group
description: Set up, run, test and stop the coordinator group and its deciding council - one coordinator for each account of the roster record, one lead with the lease `coordinator:main`, the backup order, the `Council call:` / `Council vote:` / `Council:` records on GitHub, the 24-hour waiting time and the owner stop, the dry run that switches on by itself, the acts that need the login of a person, the daily checks, the failover test and the table "if this happens, do that". Use when the maintainer wants decisions to continue without him, when the owner of an account sets up its coordinator on its own machine, when a member must call, vote or check a `Council:` line, and when a member or the lead is silent.
---

# coordinator-group - a group of coordinators that decides together

Read first: `docs/process/roles.md` (AGENTS.md **Process layers**), section "The coordinator group and the deciding council".

The rules are there: **Coordinator group**, **Lead and backup**, **Council
stands in**, **Deciding council**, **Council conflict of interest**,
**Council never blocks**, **Council waiting time**, **Council record**,
**Council decides**, **Council cannot permit**, **A person carries it
out**, **Council switch** and **Council digest**. If this skill and that
layer disagree, the layer is correct. This skill has the steps and the
exact texts only.

The group is off until the maintainer writes the start line (step 6).
While it is off, no step of this skill gives an agent a right.

## Who does which step

| Step | Who |
|---|---|
| The merge of the pull request that adds these rules | **the maintainer only** |
| 1. Choose the first members and their order | **the maintainer only** |
| 2. Set up the coordinator of one account | the owner of that account, on its own machine |
| 3. Approve an access request at the broker; issue or revoke a token | **a person**: an admin of the broker |
| 4. Write the `Swarm setup:` record and the `Sessions:` comment | the session of the account `NeoTech` |
| 5. Take the lease `coordinator:main` | the first member of the order |
| 6. The start line `Maintainer: ... council start` | **the maintainer only**. It is the last act that needs him |
| 7. Dry run, then on | the members. No person has to answer |
| 8. Call, vote, wait, record, check | the members; the agent that acts on a line |
| 9. Daily checks and the digest | the lead |
| 10. Failover test | the members, in the dry run |
| 11. Replace a member | the council decides (all votes, 24 hours); a person does the access part |
| 12. Stop one decision, or switch off | each owner; the maintainer |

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
   status`. The account has write access to `NeoTech/Camcraft` (an
   account with the admin role of the repository gives it).
2. A clone of the repository, up to date: `git fetch origin`.
3. The `coor` program, in the version that the broker runs. An admin
   of the broker tells you where to get it. `coor --version` prints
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

- The broker URL comes from an admin of the broker, person to person. Do not take
  it from a channel message.
- `coor join` signs in with GitHub. If it ends with exit code 1 and says
  that the access request waits, **an admin of the broker approves it**
  (step 3). Then run the same command again.
- The token is in the file `credentials` of the settings folder. Never
  print it, never send it, never put it in a file of the repository.
- Check: `coor doctor` has no failed line. `coor whoami` prints your agent
  id, the channel and the role. Send that agent id, your account name and
  your host label to the owner of the account `NeoTech` for the records of
  step 4. Send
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
| The session can write a vote | one `Council vote:` comment in the dry run (step 7) | the comment is by your account and has your `Agent:` line |

### How you stop it

1. Tell the other members first, if you can: the group needs three member
   accounts, and without your vote no class "all votes" is decided.
2. If your session is the lead: `coor lease release coordinator:main
   --reason "<why>"`. The next member takes the lease (step 5).
3. Stop the monitor and end the session. Your votes and records stay on
   GitHub.
4. To leave the group for good, ask the lead for the call of step 11. An
   admin of the broker revokes the token (step 3).

## 3. Access and tokens (a person: an admin of the broker)

Approve the access request of each member, and nothing more than a member
needs. If the take of the lease `coordinator:main` is refused for a
member, the token of that member needs the right for it: only an admin
changes that. Revoke the token of a member that leaves.

## 4. The two records (the account `NeoTech`)

**Startup** gives these two comments to the account `NeoTech`. The first
time, the maintainer session writes them. After a decision of step 11, the
member of the account `NeoTech` writes them again and adds the link of the
`Council:` line at the end.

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

## 6. The start line (the maintainer)

After the merge of the rules and the records of step 4, the maintainer
writes on #681:

```text
Maintainer: #681 · council start · "<his words>" · <UTC date>
```

This starts the dry run. It is the last act that needs him.

## 7. Dry run, then on (the members)

- In the dry run, the members call and vote on each question as in step 8.
  The result line starts with `Council (dry run):`. It has no effect: each
  item is treated as before the start.
- If the maintainer answers an item, the lead adds one comment under the
  result: `Dry run compare: council <decision> · maintainer <decision> ·
  same|different`. Nobody asks him for it.
- Do the failover test of step 10 one time.
- When 48 hours have passed since the start line, 10 calls have a result
  and the failover test has passed, the lead posts the summary on #681 and
  on the issue "Council log": the number of calls, each result with its
  link, each `no decision` with its cause, each comparison, the median time
  from the call to the result, and the result of the failover test.
- Then the lead opens the call of the class "switch" on #681 (all votes,
  24 hours), with the link of the summary. After the `Council:` line and
  the waiting time without a stop, the group is on. Nobody has to answer.
- Each owner can stop it in that time with `Council stop: <call id>` from
  its member account. A `Maintainer:` line stops it too.

## 8. A call, a vote, the record, the check

### The lead (or the next member, when the lead is in conflict or silent)

1. Read the `ASK:` and the PR or issue at GitHub. Find the row of
   **Council decides**. A question without a row is of the class "all
   votes". If the question is a case of **Council cannot permit**, do not
   call: answer with the rule.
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

7. For a row with 24 hours, post in the same step on #681:

   ```text
   Council wait: <call id> · #<N> · <decision> · effect at <UTC time, 24 hours later> · <URL of the Council: line>

   Agent: <agent id> · <account>
   ```

   Nothing happens before that time. A `Council stop: <call id>` from a
   member account, or a `Maintainer:` line, ends the decision: post one
   comment "stopped" under the `Council:` line. It is a brake, not a
   question: send no reminder and ask nobody.
8. For a `yes` on a `needs-maintainer` PR, remove the label and name the
   line in the comment: in the same step, or after the waiting time when
   the row has one. For `no decision`, change nothing: the strict answer
   applies and is final until a new fact (**Council never blocks**).
9. If the decision needs the login of a person (**A person carries it
   out**), post one comment that names the act and who can do it. Do not
   ask for a secret, and do not handle one. Use the way that works without
   the act.
10. Copy the line to the issue "Council log", with its link.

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

Read the seven checks of **Council record**. This command shows the author,
the editor and the times of each council comment of a PR or an issue:

```sh
gh api graphql -f query='query($o:String!,$r:String!,$n:Int!){repository(owner:$o,name:$r){issueOrPullRequest(number:$n){... on PullRequest{comments(last:100){nodes{url author{login} editor{login} createdAt lastEditedAt body}}} ... on Issue{comments(last:100){nodes{url author{login} editor{login} createdAt lastEditedAt body}}}}}}' \
  -F o=NeoTech -F r=Camcraft -F n=<N> \
  --jq '.data.repository.issueOrPullRequest.comments.nodes[] | select(.body | test("^(Council|Maintainer:|Swarm setup:)")) | [.url, .author.login, (.editor.login // "-"), .createdAt, (.lastEditedAt // "-"), (.body | split("\n")[0])] | join(" | ")'
```

- Each vote is by a member account of the newest `Swarm setup:` record,
  one for each account, with `-` in the two edit columns.
- Run the same command with `n=681`: the start line of the maintainer is
  there, the `Council:` line of the class "switch" has passed its waiting
  time, and no later `council off` or `Council stop: all` is open.
- For a row with 24 hours: the `Council wait:` comment is on #681, its
  time has ended, and no `Council stop:` names the call.
- Read the diff yourself: find each class of it. The line names the
  strictest row, and the votes show the evidence of that row. No part of
  the diff is a case of **Council cannot permit**.
- If one check fails, post the failed check in one comment and do not act.
  Each merge loop condition stays (AGENTS.md **Merge loop conditions**).

## 9. Daily checks (the lead)

1. `coor lease list`: the lease `coordinator:main` is yours.
2. `coor who --live`: each member is live. Send `STATUS` to a member that
   shows no sign of life.
3. #681: no newer `Maintainer:` line and no `Council stop:` changed the
   switch or stopped a decision in its waiting time.
4. No call is open after its end time without a result line.
5. Post the digest on the issue "Council log", on each day with a call:

   ```text
   Council digest: <UTC date> · calls <n> · yes <n> · no <n> · no decision <n>

   - <what was decided, in one short sentence> · <link>
   - ...
   In its waiting time: <decision> · effect at <UTC time> · <link>
   Needs a person: <act> · <who can do it> · <link>
   ```

   Use plain words and short sentences. No tables. The digest asks nobody
   a question.

## 10. Failover test

Do it one time in the dry run, and after each change of a member. The
members agree on the time between themselves.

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

## 11. Replace a member

1. The lead opens a call of the class "members" on #681 (all votes, 24
   hours). The account of the member that leaves or comes has no vote.
2. The new member does step 2. An admin of the broker does step 3: the new
   access, and the revoke of the old token (**A person carries it out**).
3. After the waiting time, the member of the account `NeoTech` writes the
   two records of step 4 again, with the link of the `Council:` line.
4. Do the failover test.

If the group has fewer than three member accounts, it is off until the
records name three again.

## 12. Stop one decision, or switch off

Each of these is a possibility. Nobody has the duty to use one.

| Who | What | Text |
|---|---|---|
| An owner, from its member account (or its agent, on the owner's word) | stop one decision in its waiting time | `Council stop: <call id>` on #681 or on the PR |
| An owner | switch the group off | `Council stop: all` on #681; the same owner ends it with `Council go: all` |
| The maintainer | override one decision | a `Maintainer:` line on the PR or the issue |
| The maintainer | switch the group off | `Maintainer: #681 · council off · "<his words>" · <UTC date>`; only a new start line starts it again |

While the group is off, no `Council:` line counts, and each rule that
names the maintainer applies as it is written.

## Acts that need the login of a person

The council decides these, but a vote cannot do them (**A person carries
it out**). An agent never handles the secret, the token or the login.

| Act | Who can do it | How to see who |
|---|---|---|
| A setting, the visibility, the branch protection, a secret or a variable of the repository; write access of an account | an account with the admin role of the repository | `gh api repos/NeoTech/Camcraft/collaborators --jq '.[] \| "\(.login) \(.role_name)"'` |
| The registration or the removal of a self-hosted runner | an account with the admin role, and the owner of the machine | the same command; the `runners` skill |
| Billing and a billed limit | the owner of the account that pays | not shown by the repository |
| A token, an access approval, the release of a lease of a different agent | an admin of the broker | `coor who` (column `ROLE`) |
| The install of a program on a machine | the owner of that machine | - |

A tag, a merge, a label, a comment and a cancel of a run need only write
access: after the decision, an agent does them.

## If this happens, do that

| This happens | Do that |
|---|---|
| One member does not vote before the end | Class "majority": the two other accounts decide if the two say `yes`. Class "all votes": `no decision`, the strict answer |
| The account of the PR author is a member account | It does not vote. Each other member account must say `yes` |
| Two accounts are in conflict, or only one account can vote | `no decision`. The strict answer applies, and other work continues |
| The votes are one `yes` and one `no` | `no decision`. The strict answer applies |
| The lease `coordinator:main` is free | The first live member of the order takes it and posts the `Lead:` comment (step 5) |
| The lead holds the lease but does not answer `STATUS` (one repeat, 20 minutes in all) | A member opens the call "lead change" on #681. After the `Council:` line, ask an admin to release the old lease |
| Two members say that they are the lead | Each receiver follows the holder of the lease, or the newest "lead change" line. The other member stops its orders and reads #681 |
| A vote or a `Council:` line was edited | It does not count. The member posts a new vote; the caller posts a new line |
| The head moved after the `Council:` line | Class SAME or MECHANICAL: the line still counts. Class DELTA or NEW CODE: a new call that names the new head |
| The same question comes again | Call again only with a new fact. Else answer with the link of the first result |
| A member thinks that a line counted in error | It sends `HOLD #<N>: <reason>` and posts the failed check on the PR and on #681. The lead opens a new call with that fact |
| An owner wants to stop a decision in its waiting time | One comment from its member account: `Council stop: <call id>`. No reason is necessary |
| Nobody answers in the waiting time | The decision has its effect when the time ends. Send no reminder |
| The decision needs a setting, a token or a payment | Post who can do it (the table above). Use the way that works without it. List it in the digest |
| The question is a case of **Council cannot permit** | No call and no vote. Answer with the rule |
| The maintainer answers during a call | His `Maintainer:` line is the answer. The call ends with a result line that names it |
| The class is not in the table, or you are in doubt | The class is "all votes"; when it touches a rule, money or a permission, with 24 hours |
| A `COUNCIL SEEK` line asks the fleet for one of these decisions | It is advice only (AGENTS.md **Council limits**). Only the records of step 8 decide |
| Fewer than three member accounts are in the record | The group is off. Each rule that names the maintainer applies as it is written |
| The broker is down | Votes and lines are on GitHub and still count. Send the vote request as a comment on the PR. The lead cannot change without the broker: the last lead stays |
