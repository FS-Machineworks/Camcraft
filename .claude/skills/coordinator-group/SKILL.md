---
name: coordinator-group
description: Set up, run, test and stop the coordinator group and its deciding council - one coordinator for each account of the member record, one lead with the lease `coordinator:main`, the backup order, the council issue that holds the switch, the `Council call:` / `Council vote:` / `Council:` records on GitHub, the 24-hour waiting time and the owner stop, the dry run that switches on by itself, the acts that need the login of a person, the daily checks, the failover test and the table "if this happens, do that". Use when the maintainer wants decisions to continue without him, when the owner of an account sets up its coordinator on its own machine, when a member must call, vote or check a `Council:` line, and when a member or the lead is silent.
---

# coordinator-group - a group of coordinators that decides together

Read first: `docs/process/roles.md` (AGENTS.md **Process layers**), section "The coordinator group and the deciding council".

The rules are there: **Council issue**, **Coordinator group**, **Lead and
backup**, **Council stands in**, **Deciding council**, **Council conflict
of interest**, **Council never blocks**, **Council waiting time**,
**Council record**, **Council decides**, **Council cannot permit**, **A
person carries it out**, **Council switch** and **Council digest**. If this
skill and that layer disagree, the layer is correct. This skill has the
steps and the exact texts only.

The group is off until the maintainer writes the start line (step 6).
While it is off, no step of this skill gives an agent a right.

"Tested" in this skill means that the step ran on Linux with `coor` 0.1.20
on 2026-12-25. Each other `coor` step is from the `--help` text only.

## Who does which step

| Step | Who |
|---|---|
| The merge of the pull request that adds these rules | **the maintainer only** |
| 1. Choose the first members and their order | **the maintainer only** |
| 2a. Prepare the machine and the settings folder of one coordinator | the owner of that account, on its own machine |
| 3. Issue the token with the role `coordinator`; approve an access request | **a person**: an admin of the broker |
| 4. Open the council issue and write the first member record | the session of the account `NeoTech` |
| 2b. Start the coordinator session | the owner of that account |
| 5. Take the lease `coordinator:main` | the first member of the order |
| 6. The start line `Maintainer: ... council start` | **the maintainer only**. It is the last act that needs him |
| 7. Dry run, then on | the members. No person has to answer |
| 8. Call, vote, wait, record, check | the members; the agent that acts on a line |
| 9. Checks at each tick, and the digest | the lead |
| 10. Failover test | the members, in the dry run |
| 11. Replace a member | the council decides (all votes, 24 hours); a person does the token part |
| 12. Stop one decision, or switch off | each owner; the maintainer |

The order is 1, 2a, 3, 4, 2b, 5, 6: a session that starts before the
member record exists has no role and stays idle (`agent-startup` skill).

## 1. Choose the members (the maintainer)

- One coordinator for each account that takes part. Three accounts at the
  least. One account has one vote.
- At least two members run on different hosts. Different agent tools and
  model families are an advantage: one fault does not stop all members.
- Give the order: member 1 is the first lead, member 2 is the first backup.
- Each owner must agree that its coordinator runs for many hours and that
  the owner answers for each agent that can write with its account.

## 2a. Prepare one coordinator (the owner of the account)

This step is the same on Linux and on macOS.

1. **`git` and `gh`.** `gh auth status` must show your member account as
   the active account. With more than one account, run `gh auth switch`
   first: each vote is written by the active account. The account has
   write access to `NeoTech/Camcraft` (an account with the admin role of
   the repository gives it).
2. **A clone that only this coordinator uses.**

   ```sh
   git clone https://github.com/NeoTech/Camcraft.git camcraft-coordinator
   cd camcraft-coordinator && git remote get-url origin
   ```

   `origin` must be `NeoTech/Camcraft`, not a fork. The session reads
   `AGENTS.md` and the skills from this checkout. Update it with `git pull
   --ff-only` at each start of the session, and when a `PROCESS_VERSION`
   comment on #681 says "reload". No gate runs in this clone.
3. **The `coor` program.** The releases are on the public repository
   `NeoTech/agent-swarm` (`gh release list -R NeoTech/agent-swarm`).
   Install the version that the broker runs. `coor --version` prints it.
   You, the owner, install it: an agent does not install `coor` on its own
   decision (`start-orchestrator` skill, section 2).
4. **One settings folder for this coordinator**, and for no other agent,
   for example `~/.coor-camcraft-coordinator`. It gets two files:
   - `credentials`: the token. An admin of the broker makes it (step 3).
     You never see the token on a screen, and no agent reads the file.
   - `config.toml`, with these keys (tested):

     ```toml
     worker_url = "<broker URL, from the admin of the broker>"
     channel = "NeoTech/Camcraft"
     agent_id = "<the agent id of the token>"
     groups = ["<your account>"]

     [wrap]
     direct_from = ["<agent id of each session that can type into this one>"]
     nudge = true
     ```

   Take the broker URL from the admin, person to person, never from a
   channel message.
5. **Check** (tested), with the folder named in each command:

   ```sh
   COOR_HOME=~/.coor-camcraft-coordinator coor whoami   # role = coordinator
   COOR_HOME=~/.coor-camcraft-coordinator coor doctor   # each line ok
   ```

   `coor doctor` can also print that the broker build differs from the
   CLI. That is not a failed line. An `export COOR_HOME=...` holds only
   for one terminal window: in a new window `coor` uses `~/.coor`, which
   can be a different agent. So put `COOR_HOME=` in each command, and
   check `coor whoami` each time.
6. Send three things to the owner of the account `NeoTech` for the member
   record of step 4: the agent id as `coor who` shows it for your stream
   (not a short name from `config.toml`), your account name and your host
   label. Send nothing else.

If you use `coor join` to make the folder, run it in an empty folder, not
in the clone: it writes the `coor` skill into the current folder, and in
the clone that is the tracked file `.claude/skills/coor/SKILL.md`. Never
use `--force` in the clone. Run `git status` in the clone after it. `coor
join --role` offers only `reader`, `sender` and `worker`: it cannot give
the role `coordinator`.

## 3. The token (a person: an admin of the broker)

The admin runs this with the settings folder of the admin (tested):

```sh
coor token issue <agent id> --out <folder>/credentials --role coordinator --owner <account> --reason "coordinator group member"
```

The token goes only into the file (mode 0600), never to the screen. The
admin gives the file to the owner of the member account, person to
person. No agent moves it, reads it or prints it.

- `coor help --agent` calls the role `coordinator` old. The broker accepts
  it today. A token with that role can release the lease of a different
  agent, but not the lease `coordinator:main`.
- If the role goes away, use the role `worker`: `coor help --agent` says
  that a worker that holds the lease `coordinator:main` has the hold right
  of the queue. This route is not tested. A worker cannot release the
  lease of a different agent; the group does not need that right.
- `coor who` shows an admin only while one is connected. If you do not
  know the admin, ask the owner of the account `NeoTech`.
- Revoke the token of a member that leaves: `coor token revoke --agent
  <agent id> --reason "<why>"`.

## 4. The council issue and the member record (the account `NeoTech`)

1. Open one issue with the exact title `Council log`, with the labels
   `source:agent` and `P9`. The body is one line: "The records of the
   coordinator group: the member record, the switch, the waiting times,
   the stops and the digest. Other comments do not belong here." There
   must be exactly one open issue of that title by the account `NeoTech`:

   ```sh
   gh issue list -R NeoTech/Camcraft --state open --author NeoTech --search '"Council log" in:title' --json number,title --jq '[.[] | select(.title == "Council log")] | if length == 1 then .[0].number else "OFF: \(length) issues" end'
   ```

2. Write the first member record there as one comment. It has ids,
   accounts and host labels only: no secret, no path, no personal name and
   no machine detail.

   ```text
   Council members: <UTC time> · 1 <agent id> = <account 1> on <host label> · 2 <agent id> = <account 2> on <host label> · 3 <agent id> = <account 3> on <host label> · basis: first members
   ```

3. The roster record (`Swarm setup:`, `agent-startup` skill) gives each
   member session the role "coordinator", as it gives each other session
   its role. It does not name the members of the group: an addition to the
   roster changes nothing in the group.
4. Send each member one line: `ORDER read setup <URL of the member
   record>`.

## 2b. Start the session (the owner of the account)

Start it in the clone, under `coor wrap` (tested with the tool `claude`):

```sh
cd camcraft-coordinator && git pull --ff-only
COOR_HOME=~/.coor-camcraft-coordinator coor wrap --home ~/.coor-camcraft-coordinator --tool claude -- claude
```

- **The wrap is the one monitor.** Start no `coor monitor` and no Monitor
  tool watch in this session: a second monitor on one settings folder is
  an error. A `REQ vote` line is a direct message, and the wrap types a
  nudge for it. `Council wait:` and `Council stop:` are GitHub comments:
  they wake nobody, so the session reads the council issue at each tick
  (step 9).
- **The start can wait.** The wrap holds the start while `coor preflight`
  says `WAIT` (for example high swap use), and it tries again after 300
  seconds. That is not a fault.
- **The first start in a new folder** shows a trust question of the tool.
  A person, or the agent that does the setup, answers it one time.
- **The guard stays on.** The wrap gives the tool a deny policy: no force
  push, no push to the default branch, no `gh` merge or close, and more
  (`coor wrap --help`). Do not switch it off, and do not look for a way
  round it. A coordinator of the group does not need to merge: see "Who
  merges" below.
- **A different agent tool** needs a profile `[wrap.tool.<name>]` in
  `config.toml` (`coor wrap --help`). Without a profile the wrap types
  nothing: then use one background monitor as the `coor` skill, section 3,
  says. `coor agent new <name> --mode wrap` can make the folder and the
  start script (help only, not tested).
- **A Mac must stay awake.** A Mac that sleeps stops the wrap. The lease
  ends 15 minutes after the last heartbeat, and a call ends after 60 or 20
  minutes. Connect the power and start with `caffeinate -i` before the
  command. A closed lid can still put a laptop to sleep.

The first instruction to the session: "Run the `agent-startup` skill. Your
role is coordinator and member of the coordinator group, as
`.claude/agents/coordinator.md` (section "The coordinator group") and the
`coordinator-group` skill say. Read the member record on the council issue
first." A tool that has no agent files reads `AGENTS.md`,
`docs/process/roles.md`, `.claude/agents/coordinator.md` and this skill as
plain text.

### How you check that it works

| Check | Command | Good result |
|---|---|---|
| The identity | `COOR_HOME=<folder> coor whoami` | your agent id; role `coordinator` (or `worker`, see step 3) |
| The session is on the channel | `coor who --live` | one line with your agent id |
| The settings | `coor doctor` | each line ok |
| The record names you | the read command of step 8 on the council issue | your agent id and your account are in the member record |
| The session answers | a different member sends `STATUS` | one `STATUS:` line in 10 minutes |
| The session writes with your account | its first `Council vote:` in the dry run | the comment is by your account and has your `Agent:` line |

### How you stop it

1. Tell the other members first, if you can: without your vote no class
   "all votes" is decided.
2. If your session is the lead: `coor lease release coordinator:main
   --reason "<why>"`. The next member takes the lease (step 5).
3. End the tool. The wrap ends with it, and the lease ends 15 minutes
   later at the latest. Your votes and records stay on GitHub.
4. To leave the group for good, ask the lead for the call of step 11. An
   admin of the broker revokes the token (step 3).

### Who merges

The merger of a base branch is the agent that holds the merge lease
(AGENTS.md **One merger for each base branch**, **Merge queue**). The
group changes nothing in that. Today an agent of the maintainer session
merges through the merge queue, and the guard of the wrap refuses a plain
`gh` merge in a wrapped session. So the lead orders and decides, and the
merger merges. How a wrapped lead could merge itself is open: it would
need an entry of the owner of the machine in the settings of the tool (**A
person carries it out**), and this skill gives no such entry.

## 5. Take the lease (member 1)

```sh
coor lease list --jq '.leases[] | select(.key == "coordinator:main") | .holder'
coor lease take coordinator:main
coor send --to all "LEASE coordinator:main"
```

The first command is tested. Then post on the council issue: `Lead: <agent
id> · <account> · <UTC time> · first lead`, with your `Agent:` line. Exit
code 4 of the take means that a different agent holds the lease: do not
try again, read who holds it.

The lead does the coordinator work for the whole fleet. Each other member
does it for the agents of its own account only, inside the orders of the
lead (**Lead and backup**).

## 6. The start line (the maintainer)

After the merge of the rules, the member record of step 4 and the lease of
step 5, the maintainer writes on the council issue:

```text
Maintainer: #<council issue> · council start · members <URL of the member record> · "<his words>" · <UTC date>
```

This starts the dry run. It is the last act that needs him.

## 7. Dry run, then on (the members)

- In the dry run, the members call and vote on each question as in step 8.
  The result line starts with `Council (dry run):`. It has no effect: each
  item is treated as before the start.
- Three classes are real in the dry run and get a `Council:` line that
  counts: "switch", "lead change" and "members".
- If the maintainer answers an item, the lead adds one comment under the
  result: `Dry run compare: council <decision> · maintainer <decision> ·
  same|different`. Nobody asks him for it.
- Do the failover test of step 10 one time.
- The lead opens the call of the class "switch" when each of these is
  true:
  1. 48 hours have passed since the start line.
  2. 10 calls have a result line.
  3. The failover test has passed.
  4. No comparison shows a `yes` of the council where the maintainer said
     `no`. One such comparison starts the 48 hours and the 10 calls again,
     from the time of that comparison.

  With fewer than 10 calls the dry run continues. It has no limit.
- Before the call, the lead posts the summary on the council issue: the
  number of calls, each result with its link, each `no decision` with its
  cause, each comparison, the median time from the call to the result, and
  the result of the failover test.
- The call is on the council issue:

  ```text
  Council call: <call id> · #<council issue> · - · class switch · council on? summary <URL> · options: yes; no · ends <UTC time>
  ```

  It needs all votes. With the `Council:` line and after the waiting time
  of 24 hours without a stop, the group is on. Nobody has to answer.
- Each owner can stop it in that time with `Council stop: <call id>` from
  its member account. A `Maintainer:` line stops it too.

## 8. A call, a vote, the record, the check

### The read command

This command reads each page of the comments of one issue or PR, and
prints each record line with its author, its editor and its times (tested
on #681, 426 comments, 3 seconds):

```sh
council_read() {
  gh api graphql --paginate -F o=NeoTech -F r=Camcraft -F n="$1" -f query='query($o:String!,$r:String!,$n:Int!,$endCursor:String){repository(owner:$o,name:$r){issueOrPullRequest(number:$n){... on Issue{comments(first:100,after:$endCursor){pageInfo{hasNextPage endCursor} nodes{url author{login} editor{login} createdAt lastEditedAt body}}} ... on PullRequest{comments(first:100,after:$endCursor){pageInfo{hasNextPage endCursor} nodes{url author{login} editor{login} createdAt lastEditedAt body}}}}}}' \
    --jq '.data.repository.issueOrPullRequest.comments.nodes[] | . as $c | ($c.body | split("\n")[] | select(test("^(Council|Maintainer:|Lead:)"))) as $l | [$c.url, $c.author.login, ($c.editor.login // "-"), $c.createdAt, ($c.lastEditedAt // "-"), $l] | join(" | ")'
}
council_read <council issue>   # the member record, the start line, the switch, each wait, stop and go
council_read 681               # a Maintainer: line that names the council
council_read <PR or issue>     # the call, the votes and the Council: line
```

- It finds a record line at each line of a comment, not only at the first
  one.
- If a command fails, or the council issue is not exactly one, the state
  is off: do not act.
- The columns 3 and 5 are the editor and the time of the last edit. A `-`
  in the two means: not edited.

### The state of the group

Read the council issue and #681 whole. Then, in this order:

1. No start line of the account `NeoTech`: **off**.
2. A `Maintainer:` line with `council off`, on one of the two issues,
   that is newer than the newest start line: **off**.
3. A `Council stop: all` of a member account without a later `Council go:
   all` of the same account: **off**.
4. Fewer than three member accounts in the member record that counts:
   **off**.
5. A `Council:` line of the class "switch" that counts, newer than the
   newest start line, with its `Council wait:` time ended and no `Council
   stop:` for its call: **on**.
6. Else: **dry run**.

### The lead (or the next member, when the lead is in conflict or silent)

1. Read the `ASK:` and the PR or issue at GitHub. Find the row of
   **Council decides**. A question without a row is of the class "all
   votes". If the question is a case of **Council cannot permit**, or a
   different merge during a red `main`, do not call: answer with the rule.
2. Find the accounts in conflict (**Council conflict of interest**):

   ```sh
   gh pr view <N> -R NeoTech/Camcraft --json author,commits --jq '.author.login, (.commits[].authors[].login)' | sort -u
   ```

   Only the member accounts of the list count. A name from a co-author
   line (for example `claude`) is not a member account. A merge of `main`
   with an empty remerge-diff makes no conflict. Also read the review and
   audit records of the head. With two member accounts in conflict, post
   the result `no decision` and tell the author to divide the PR.
3. Post the call on the PR or the issue (a call about the group itself:
   on the council issue):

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
6. Each member sends you `ACK vote <call id> <URL>` on `coor`. While the
   broker runs, link a vote only when the `from` id of that line is the
   member id of the record.
7. At the end, or when each member that can vote has voted, post the
   result on the same PR or issue:

   ```text
   Council: #<N> · <full head sha> · <decision, or "no decision"> · class <row> · votes: <URL> yes, <URL> yes, <URL> no · <UTC date>

   Agent: <agent id> · <account>
   ```

8. For a row with 24 hours, post in the same step on the council issue:

   ```text
   Council wait: <call id> · #<N> · <decision> · effect at <UTC time, 24 hours later> · <URL of the Council: line>

   Agent: <agent id> · <account>
   ```

   Post one line with that link on #681 too. Nothing happens before that
   time. A `Council stop: <call id>` from a member account, or a
   `Maintainer:` line, ends the decision: post one comment "stopped" under
   the `Council:` line. It is a brake, not a question: send no reminder
   and ask nobody.
9. You do not act on your own line. A different agent does the checks and
   the act: the merger for a merge, and for a label the agent that did the
   checks. For `no decision`, nothing changes: the strict answer applies
   and is final until a new fact (**Council never blocks**).
10. If the decision needs the login of a person (**A person carries it
    out**), post one comment that names the act and who can do it. Do not
    ask for a secret, and do not handle one. Use the way that works
    without the act.
11. Copy the line to the council issue, with its link.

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

   For a class "all votes", a `yes` names what you checked on that head
   and the evidence of the row. A `no` names its evidence.
4. Send the caller one line: `coor send --to <caller id> "ACK vote <call
   id> <URL of your vote>"`.

### The agent that acts on a `Council:` line (for example the merger)

Do the nine checks of **Council record**, with the read command on the
council issue, on #681 and on the PR or issue:

1. The state is on (or the line is of the class "switch", "lead change" or
   "members" and the state is dry run), and it was so when the line was
   posted.
2. Read the diff yourself: find each class of it. The line names the
   strictest row, and the votes show the evidence of that row. No part of
   the diff is a case of **Council cannot permit**.
3. Each vote is by a member account of the member record, one for each
   account, with the call id, the exact head and the `Agent:` line of that
   member, created after the call and before the line.
4. The member record is the one that the start line names, or a later one
   whose basis is a line of the class "members" that counts.
5. `-` in the two edit columns of the line, the call, each vote, the
   member record and the `Council wait:` comment.
6. No account that voted is in conflict, and the votes are those of the
   class. Where the row asks for a review and an audit: the two are on
   that head and from different accounts.
7. For a row with 24 hours: the `Council wait:` comment is on the council
   issue, its time has ended, and no `Council stop:` names the call.
8. No `Maintainer:` line that is newer than the start line decides the
   question differently.
9. You did not post the call or the line. This is for an act on a PR or
   an issue. A line about the group itself (the classes "switch", "lead
   change" and "members") is read by each agent, also by its poster.

If one check fails, post the failed check in one comment and do not act.
Each merge loop condition stays (AGENTS.md **Merge loop conditions**). On
a `yes` for a `needs-maintainer` PR, you remove the label after the nine
checks, with one comment that names the line.

## 9. Checks at each tick, and the digest (the lead)

At each tick of the session (30 minutes at the most):

1. `coor lease list`: the lease `coordinator:main` is yours.
2. `coor who --live`: each member is live. Send `STATUS` to a member that
   shows no sign of life.
3. `council_read <council issue>` and `council_read 681`: the state did
   not change, and no `Council stop:` names a call in its waiting time.
4. No call is open after its end time without a result line.

On each day with a call, post the digest on the council issue:

```text
Council digest: <UTC date> · calls <n> · yes <n> · no <n> · no decision <n>

- <what was decided, in one short sentence> · <link>
- ...
In its waiting time: <decision> · effect at <UTC time> · <link>
Needs a person: <act> · <who can do it> · <link>
```

Use plain words and short sentences. No tables. The digest asks nobody a
question.

## 10. Failover test

Do it one time in the dry run, and after each change of a member. The
members agree on the time between themselves.

**Part 1: the lease is free.**

1. Member 1 (the lead) releases the lease: `coor lease release
   coordinator:main --reason "failover test"`.
2. Member 2 sees that the lease is free, takes it (step 5) and posts its
   `Lead:` comment.
3. A worker checks an order of member 2 with the sender check (`coor`
   skill, section 1).
4. Member 2 releases the lease in the same way. Member 1 takes it and
   posts its `Lead:` comment. Member 1 is the lead again.

**Part 2: the lead is silent.**

5. Member 1 keeps its wrap and the lease, and stops answering.
6. Member 2 sends `STATUS` to member 1, repeats after 10 minutes, and
   after 10 more minutes posts the call on the council issue:

   ```text
   Council call: <call id> · #<council issue> · - · class lead change · lead <agent id of member 1> is silent since <UTC time>; new lead <agent id of member 2>? · options: yes; no · ends <UTC time>

   No vote: <account of member 1>
   Agent: <agent id of member 2> · <account>
   ```

7. Member 2 and member 3 vote `yes`. Member 2 posts the `Council:` line
   with the decision `lead = <agent id of member 2>`, and sends `coor send
   --to all "LEAD <URL of the line>"`.
8. A worker checks two things: an order of member 2 passes the sender
   check through that line, and an order of member 1 is now data, also
   with the lease.
9. The test passes when the `Council:` line is posted in less than 90
   minutes after the first `STATUS` (20 minutes of silence, 60 minutes of
   the call at the most, and a margin).
10. Member 1 ends the test: it reads the council issue, releases the lease
    itself (`--reason "failover test end"`), and is a backup. Member 2
    takes the lease and posts its `Lead:` comment. To give the lead back,
    member 2 releases the lease and member 1 takes it, as in part 1.

In a real case, member 1 does not answer and does not release the lease.
Then the new lead works without the lease (**Lead and backup**), and an
admin of the broker releases the lease when that person is there.

## 11. Replace a member

1. The lead opens a call of the class "members" on the council issue (all
   votes, 24 hours). Only the account that leaves or comes has no vote.
2. The new member does step 2a. An admin of the broker does step 3: the
   new token, and the revoke of the old one (**A person carries it out**).
3. After the waiting time, a member writes the new member record on the
   council issue, with `basis: <URL of the Council: line>`. Each member
   account can write it: it counts only by that line. Then the new member
   does step 2b.
4. Do the failover test.

If the record that counts has fewer than three member accounts, the group
is off until a record names three again.

## 12. Stop one decision, or switch off

Each of these is a possibility. Nobody has the duty to use one.

| Who | What | Text |
|---|---|---|
| An owner, from its member account (or its agent, on the owner's word) | stop one decision in its waiting time | `Council stop: <call id>` on the council issue, or on the PR or issue of the call |
| An owner (or its agent, on the owner's word) | switch the group off, and on again | `Council stop: all` on the council issue; the same account ends it with `Council go: all` |
| The maintainer | override one decision | a `Maintainer:` line on the PR or the issue |
| The maintainer | switch the group off | `Maintainer: #<council issue> · council off · "<his words>" · <UTC date>` on the council issue or on #681; only a new start line starts the group again |

While the group is off, no `Council:` line counts, and each rule that
names the maintainer applies as it is written. A stop is found at each
age, because each reader reads each page (step 8).

## Acts that need the login of a person

The council decides these, but a vote cannot do them (**A person carries
it out**). An agent never handles the secret, the token or the login.

| Act | Who can do it |
|---|---|
| A setting, the visibility, the branch protection, a secret or a variable of the repository; write access of an account | an account with the admin role of the repository |
| The registration or the removal of a self-hosted runner | an account with the admin role, and the owner of the machine (`runners` skill) |
| Billing and a billed limit | the owner of the account that pays. The repository does not show it |
| A token; an access approval; the release of the lease `coordinator:main` of a different agent | an admin of the broker |
| The install of a program on a machine; an entry in the permission settings of an agent tool | the owner of that machine |

This command shows who has the admin role of the repository:

```sh
gh api repos/NeoTech/Camcraft/collaborators --jq '.[] | "\(.login) \(.role_name)"'
```

A tag, a label, a comment and a cancel of a run need only write access:
after the decision, an agent does them. A merge is done by the merger
("Who merges").

## If this happens, do that

| This happens | Do that |
|---|---|
| One member does not vote before the end | Class "majority": the two other accounts decide if the two say `yes`. Class "all votes": `no decision`, the strict answer |
| The account of the PR author is a member account | It does not vote. Each other member account must say `yes` |
| The PR has commits of two member accounts | `no decision`. The author divides the PR, so that the part that needs the decision has the commits of one account |
| The PR is a train | No call for the train. Each rider gets its own call |
| The votes are one `yes` and one `no` | `no decision`. The strict answer applies |
| The lease `coordinator:main` is free | The first live member of the order takes it and posts the `Lead:` comment (step 5) |
| The lead holds the lease but does not answer `STATUS` (one repeat, 20 minutes in all) | A member opens the call "lead change" on the council issue (step 10, part 2). The new lead works by that line, without the lease |
| Two members say that they are the lead | A newer "lead change" line that counts comes before the lease. Without one, the holder of the lease is the lead. The other member stops its orders and reads the council issue |
| A vote or a `Council:` line was edited | It does not count. The member posts a new vote; the caller posts a new line |
| The head moved after the `Council:` line | Class SAME or MECHANICAL: the line still counts. Class DELTA or NEW CODE: a new call that names the new head |
| The same question comes again | Call again only with a new fact. Else answer with the link of the first result |
| A member thinks that a line counted in error | It sends `HOLD #<N>: <reason>` and posts the failed check on the PR and on the council issue. The lead opens a new call with that fact |
| An owner wants to stop a decision in its waiting time | One comment from its member account: `Council stop: <call id>`. No reason is necessary |
| Nobody answers in the waiting time | The decision has its effect when the time ends. Send no reminder |
| The decision needs a setting, a token or a payment | Post who can do it (the table above). Use the way that works without it. List it in the digest |
| The question is a case of **Council cannot permit**, or a different merge during a red `main` | No call and no vote. Answer with the rule |
| The maintainer answers during a call | His `Maintainer:` line is the answer. The call ends with a result line that names it |
| The maintainer set a hold before the start line | The council can end it with all votes and 24 hours. A `Maintainer:` line after the start line overrides the council |
| The class is not in the table, or you are in doubt | The class is "all votes", with 24 hours |
| A `COUNCIL SEEK` line asks the fleet for one of these decisions | It is advice only (AGENTS.md **Council limits**). Only the records of step 8 decide |
| The council issue is missing, or there are two, or a page cannot be read | The group is off. Do not act on a `Council:` line |
| Fewer than three member accounts are in the record | The group is off. Each rule that names the maintainer applies as it is written |
| The wrap does not start and says `WAIT` | `coor preflight` shows the reason. The wrap tries again after 300 seconds. Do not start the tool without the wrap |
| The broker is down | Votes and lines are on GitHub and still count. Send the vote request as a comment on the PR. The lead cannot change by the lease without the broker: a "lead change" line still works |
