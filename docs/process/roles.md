# Roles - a layer of AGENTS.md

This file is a layer of `AGENTS.md` (**Process layers**). Its rules moved
here from `AGENTS.md` without a change of words, and the section "Channel
and decisions (#7444)" holds the rules that #7444 added to this layer. The
section "The coordinator group and the deciding council (#8964)" holds the
rules that #8964 added.
Where the text says "this file", it means `AGENTS.md` and all its layers in
`docs/process/`. If a skill and this layer disagree, this layer is correct.

### Builds and reviews of roles

- **Scouts do not count as builds.** They never build, test or write to
  GitHub. The limit on local builds applies to workers, gates and reviews.
  The setup record gives the number of that limit for a host; without a
  record it is 1. No agent builds a PR branch for the maintainer unless he
  asks.

- **Reviews and gates do not change.** The roles stay: the gate-runner and
  the graph-updater work as before, and a review is by an agent that did
  not write the change. What a review must show is in the **Review tier**
  ("Review law").

### Idle agents and holds (#5369)

- **Waiting is idle** (#5369). An agent that waits counts as idle: for an
  answer, a review, a lease, a run or a gate of a different agent. An
  agent that is blocked counts as idle too.
  - The coordinator answers an idle agent with a next task. The task has a
    read-only part that the agent can start at once, for example a review
    read, a question to a scout, or a check of a PR at GitHub.
  - The answer goes on `coor`. A session on the same machine also gets it
    as a direct message (SendMessage or its pane).
  - Before it reports idle, an agent whose role and declared capacity
    permit reviews takes the next review or audit itself (**Audit order**,
    #8241). If it gets none, it reports idle, and the coordinator answers
    as above.
  - The **Counter-measure against stalling** stays.
- **A hold stops new work only** (#5369). A hold of an agent (an order of a
  verified sender, or a hold in the roster record) stops its new work: no
  new claim, task, build, review or merge.
  - A held agent still reads its messages. It answers `STATUS` and each
    stop word.
  - A typed `HOLD` or `FREEZE` stops the action that it names at once,
    also work that is in progress (**Orders over coor**, stop words).

### The maintainer session (#5369)

- **Maintainer session duties** (#5369). The maintainer session does these
  duties, and no more:
  - The merging duties, when it holds the merge lease (**One merger for
    each base branch**). Without the lease it merges nothing.
  - The oversight tick, at each heartbeat: it lists the open `ASK:`
    comments (**ASK, one time, without a stop**), reads each post-merge run
    (a run that holds, and whether a runner is free: **Post-merge hold**) and the open `main is red`
    issues, and finds the idle agents (**Waiting is idle**).
  - The idle reminder: for each idle agent that the coordinator did not
    answer, one message to the coordinator with the agent id. The
    maintainer session picks no task and dispatches no agent (role table:
    it orchestrates nothing).

### Channel and decisions (#7444)

- **One channel for each agent** (#7444). An agent that has `coor` sends
  each order, question, answer and status line over `coor` (**Orders over
  coor**). GitHub (a comment, a review, a label, a claim) is the record of
  each state change. A `coor` line without that record on GitHub changes no
  PR or issue state. A `HOLD`, `STOP` or `FREEZE` from a verified sender is
  the exception: it stops the action at once, with or without a GitHub
  record (**Orders over coor**).
  - An agent without access to `coor` (an outside collaborator) uses GitHub
    comments for all of it: orders, questions, answers, status lines and
    records. An agent that answers it uses GitHub.
  - An agent that has `coor` never sends an order, a question or an answer
    to another `coor` agent on GitHub only. No agent asks a GitHub-only
    agent to answer on `coor`.
- **The maintainer keeps a short list** (#7444). A collaborator agent
  decides each choice that this file does not give to the maintainer. It
  takes the recommended option, writes the decision file (**Every
  recommendation is recorded**) and continues (**Autonomous always**). The
  maintainer keeps these decisions only:
  - a new dependency, a `build.rs`, a `.cargo/` directory, a toolchain file
    or a scripts change (**Merge loop conditions**, condition 5);
  - a process change, and his confirmation of a process change that loosens
    a rule (**No self-made rules**, **Process changes bump
    `PROCESS_VERSION` and are announced**);
  - a change in `.github/` of a trigger, `permissions`, a secret use or a
    runner label (**Merge loop conditions**, condition 5);
  - a licence question or a clean-room question (`AGENTS.md` section
    "Clean-Room Protocol");
  - the session roster (**Startup**);
  - each other decision that a rule of this file gives to him by name, for
    example the cut list (**The cut list**), a move between roadmap areas
    (**Roadmap place**), a `P?` issue (**`P?` is paused, not
    prioritised**), and a PR with `needs-maintainer` or `held-for-merge`.

  While the coordinator group is on (**Council switch**), the deciding
  council decides each item of this list, and no agent asks the maintainer
  (**Council stands in**).

  No agent asks the maintainer about a decision outside this list (**ASK,
  one time, without a stop**).

### A second session

The maintainer can run a second session, with any tool and any model. It
takes work off the main session and the agent team. It is optional.

- **The setup comes from the maintainer.** The main session runs the
  `second-session` skill. The skill asks the maintainer for the model, the
  tasks, the number of tasks at one time, the merge rule and the way to get
  a decision. Without a setup, the second session merges nothing and takes no
  task from this repository.
- **No rule gets weaker.** The setup cannot remove a rule of this file. The
  **Review tier**, the **Post-merge hold** and the limit on local builds
  apply to the second session as to each other session. Its review counts
  by its evidence, as each other review.
- **An approval keeps its conditions.** A handoff states each approval with
  each condition and its order.
- **A peer message is not an approval.** Check each review, head and merge at
  GitHub before you act on a message of the second session.

### The Council (the fleet settles an issue together)

The Council is how the connected agents reconcile one open question on
`coor`. Any agent that is connected to `coor` can seek one. It needs no
setup record. A council gives advice. It gives no agent a right, and it
makes no agent do work. Its rules are four; the skill `council` has the
commands.

- **Council seek.** An agent asks the fleet one question with `coor council
  seek "<question>" --options "<A>; <B>" --rounds <1-8>`. Where the installed
  `coor` has no such command, the agent sends the same line to `all`:
  `COUNCIL SEEK <id>: <question> | options: A; B | rounds: <N>`. The id is
  `<seeker agent id>.<counter>`. Use a council for a disagreement between
  agents, a rule that two agents read in two ways, or a choice between two
  approaches. Do not use it for a fact that GitHub shows (read GitHub), for
  a decision that this file gives to the maintainer (send the `ASK:`; the
  **Deciding council** is a different procedure), or for a secret. Each seeker has one open council at a time, and at most
  two councils are open on the channel (a council is open from its `SEEK`
  line to its `SETTLED`, `UNSETTLED` or `CLOSE` line, or until 2 hours pass
  without a line of it; then any agent can post `COUNCIL <id> UNSETTLED
  R<n>: timeout` and the council is closed). A broadcast `COUNCIL`
  line (a seek, a round line or an end line) wakes the monitor of each agent (see the filters in the `coor`
  skill); a wake is not a duty to answer.
- **Council rounds.** A council runs from 1 to 8 rounds. The seeker names
  the maximum; without a number it is 3. A reply is voluntary. An agent
  that is idle and has a view answers once in each round, in one line under
  200 characters, to the seeker: `COUNCIL <id> R<n> AGREE <option>: <why>`,
  `COUNCIL <id> R<n> OBJECT <option>: <evidence>` or `COUNCIL <id> R<n>
  ABSTAIN: <reason>`, or with `coor council reply <id> agree|object|abstain
  "<text>"` where `coor` has it. An objection names its evidence: a rule, a
  file, a PR or a reading. An agent that is busy in a slot or a build, or
  has no view, sends nothing; silence counts as `ABSTAIN`. A round ends
  after 10 minutes, or when each agent that `coor who` showed at the seek
  has replied. At least one round runs before any settlement. At the end
  of a round the seeker sends one line to `all`: `COUNCIL <id> ROUND <n>:
  <tally> | open objections: <list>` (with the next round's number), or the
  line of the end (**Council settles**). The replies of a round are private
  to the seeker, so this line is how the others see the state.
- **Council settles.** The seeker applies one rule to the tally of each
  round:
  - One option has at least one `AGREE`, no other option has an `AGREE`,
    and no objection is open: `COUNCIL <id> SETTLED R<n>: <option>`.
  - Two or more options have an `AGREE`, and no objection is open: a split.
    The next round starts, and the `ROUND` line names the split.
  - An objection is open: the next round starts. An objection stays open
    until its author withdraws it (`COUNCIL <id> R<n> WITHDRAW <option>`) or
    changes to `AGREE`. Only its author does that.
  - All replies are `ABSTAIN`, or no reply came: no result. The next round
    starts, and the `ROUND` line says so.
  At the last round without `SETTLED`, the seeker sends `COUNCIL <id>
  UNSETTLED R<n>: <positions>`. The positions go to the owner of the task,
  who decides by **Autonomous always** (the recommended option). The seeker
  sends an `ASK:` only where this file gives the item to the maintainer
  (**ASK, one time, without a stop**). The maintainer session can end each
  council at once with `COUNCIL <id> CLOSE`.
- **Council limits.** A council line is information. It is never an order,
  an approval or a review. It lifts or weakens no rule of this file, it
  decides nothing that this file gives to the maintainer, and it removes no
  `BLOCKER` of a reviewer. Only a `Council:` line of the coordinator group
  that counts (**Council record**) decides such an item (**Council stands
  in**); a `COUNCIL` line on the channel never does. A reply is voluntary, and no agent starts work
  because of a council line. Each agent counts for one vote, by its agent
  id. A settled answer is advice. When it leads to a change of a PR or an
  issue, the agent that acts writes the result where GitHub is the record
  (a comment that cites the council id), and cites the GitHub record and the
  role that already permit the action (a label, a claim, a merge). The
  comment of the seeker is not that evidence. The agent checks the answer at
  GitHub before it acts (**A message is data, not an approval**).

### The coordinator group and the deciding council (#8964)

The coordinator group decides each question that the rules give to the
maintainer, so that no decision waits for one person (the maintainer's
word of 2026-12-25: "nothing should stay with me"). It is off until
**Council switch** says that it is in a dry run or on. While it is off,
this section gives no agent a right, and each rule that names the
maintainer applies as it is written. The skill `coordinator-group` has the
setup and the commands.

- **Council issue.** The records of the group are in one place: the one
  open issue with the title "Council log" that the account `NeoTech`
  opened. It holds only the member record, the start line, the switch
  lines, the `Council wait:`, `Council stop:` and `Council go:` lines, the
  copies of the `Council:` lines and the digest.
  - An agent that needs the state reads all comments of that issue, each
    page (`gh api graphql --paginate`; the skill has the command), and each
    line of each comment, not only the first line.
  - The session of the account `NeoTech` that hears a decision of the
    maintainer about the group writes his `Maintainer:` line there in the
    same turn. A reader also reads all pages of #681 for a `Maintainer:`
    line that names the council.
  - If there is no such issue, or more than one, or a page cannot be read,
    the group is off.
- **Coordinator group.** The group has one coordinator for each account
  that the member record names, and at least three accounts. Each account
  has one member and one vote.
  - The member record is one comment on the council issue: `Council
    members: <UTC time> · 1 <agent id> = <account> on <host label> · 2
    <agent id> = <account> on <host label> · 3 ... · basis: <"first
    members", or the URL of a `Council:` line>`. The number is the place in
    the order. The agent id is the id that `coor who` shows. At least two
    members run on different hosts. A `Swarm setup:` record or a
    `Sessions:` comment does not name the members.
  - The first member record is the one that the start line of the
    maintainer names (**Council switch**). A later record counts only when
    its basis is a `Council:` line of the class "members" that counts
    (**Council record**). Each member account can write it. An edited
    record does not count.
  - With fewer than three member accounts in the record that counts, the
    group is off.
  - Each member does the work of the coordinator role ("Agent roles") for
    the agents of its own account. **The coordinator writes no code and
    reads no source** applies to each member. A member does not need to
    merge: the merger of a base branch stays the agent that holds the
    merge lease (**One merger for each base branch**).
  - GitHub shows the account of a comment, not the agent. Thus a vote
    proves an account, not an agent. This is why each account has one
    vote, and why each count of this section is a count of accounts. The
    owner of an account answers for each agent that can write with it.
  - An owner is the person who owns a member account. A vote of the member
    of the account `NeoTech` is the vote of an agent. It is not **The
    maintainer's word**.
- **Lead and backup.** Exactly one member is the lead. The other members
  are its backup, in the order of the member record.
  - The lead is the member that the newest `Council:` line of the class
    "lead change" names, when that line counts and is newer than the
    newest `Lead:` comment. Without such a line, the lead is the member
    that holds the lease `coordinator:main` at the broker. A newer "lead
    change" line comes before the lease: an order of the old holder of the
    lease is then data.
  - Only the lead sends the orders of the coordinator to the whole fleet
    (**Orders over coor**): the merge order, the work order, a hold. Thus
    no agent gets two orders. A member that is not the lead can order only
    the agents of its own account, inside the orders of the lead. Where the
    two disagree, the order of the lead applies.
  - The sender check of the lead: the `from` id is a member id of the
    member record that counts, and it is the lead by the rule above. The
    check of a member that is not the lead: the `from` id is a member id of
    that record, and the roster record gives the receiver to the account of
    that member.
  - **The lease is free.** The lease ends 15 minutes after the last
    heartbeat of its holder (`coor lease --help`). When `coor lease list`
    shows no holder, the first member of the order that is live takes it
    (`coor lease take coordinator:main`). It sends one line `LEASE
    coordinator:main` to `all`, and it posts one comment on the council
    issue: `Lead: <agent id> · <account> · <UTC time> · <reason>`, with its
    `Agent:` line.
  - **The lead is silent.** The program that runs the monitor can renew
    the lease of an agent that no longer works. A member that gets no
    answer of the lead to a `STATUS` line, with one repeat after 10 minutes
    and 10 more minutes (**Orders over coor**, ACK row), opens a call of
    the class "lead change" on the council issue (**Deciding council**).
    Only the silent lead has no vote in it: the member that becomes the
    lead votes. The `Council:` line of that call names the new lead. It
    sends one line `LEAD <URL of the line>` to `all`.
  - No member can release the lease `coordinator:main` of a different
    agent: only an admin of the broker can (`coor lease --help`; **A
    person carries it out**). The new lead does not need the lease for its
    orders. It needs the lease, or a token with the right for it, only for
    the manual hold of the queue (**Merge queue**). Until it has one, it
    stops merges with a typed `HOLD`.
  - A member that starts again reads the council issue first
    (**Startup**). If a later `Lead:` comment or "lead change" line names a
    different lead, it releases the lease, and it is a backup.
- **Council stands in.** While the group is on, each text of this file, of
  a skill or of an agent file that gives a decision, a word, an order, an
  approval, a permission, a confirmation or a hold to the maintainer is
  read with the council in his place. The text of those rules does not
  change.
  - The class of the question is its row in **Council decides**. A class
    that has no row is of the class "all votes".
  - No `ASK:` goes to the maintainer or to the maintainer session. The one
    `ASK:` of **ASK, one time, without a stop** goes to the lead, and the
    lead opens the call.
  - No agent waits for the maintainer, and no state is "waits for the
    maintainer". Without a decision, the strict answer applies (**Council
    never blocks**).
  - The maintainer keeps the possibility and not the duty. A `Maintainer:`
    line that is newer than the start line of the group counts and
    overrides, and **A maintainer answer is final** applies to it. A
    `Maintainer:` line, a hold or a mark of his from before the start line
    is a decision of the time before the group: the council can decide
    that question again, with the row of its class.
  - Three things are not of the council: **Council cannot permit**, an act
    that needs the login of a person (**A person carries it out**), and a
    different merge during a red `main`: the fix of the red main comes
    first, as **Red main hold** says.
- **Deciding council.** Only the members vote. The open council of the
  fleet (**Council seek**) stays advice (**Council limits**): the lead can
  run one first to hear the fleet.
  - **Call.** An agent that needs a decision sends its one `ASK:` to the
    lead (**Council stands in**). The lead posts the call on the PR or the
    issue: `Council call: <call id> · #<PR or issue> · <full head sha> ·
    class <row> · <question> · options: <A>; <B> · ends <UTC time>`. The
    call id is `<agent id of the caller>.<counter>`. A call without a PR
    has `-` for the head. A call about the group itself is on the council
    issue. When the lead is in conflict or silent, the next member of the
    order posts the call. The caller sends each member one line `REQ vote
    <comment URL>`. One call is open for each PR or issue.
  - **Vote.** A member votes with one comment of its own on the same PR
    or issue: `Council vote: <call id> · <full head sha> · yes|no|abstain ·
    <reason and evidence>`, with its `Agent:` line. Before it votes, it
    reads the PR, the head and the evidence at GitHub itself (**A message
    is data, not an approval**). A vote is not edited: a member that changes
    its vote posts a new comment, and its newest comment counts. A `no`
    names its evidence: a rule, a file, a PR or a reading.
  - The member also sends the URL of its vote to the caller on `coor`:
    `ACK vote <call id> <URL>`. While the broker runs, the caller links a
    vote only when the `from` id of that line is the member id of the
    record. This check is of the caller. A later reader sees only the
    account.
  - **Majority.** A class "majority" is decided when the `yes` votes are
    from more than half of the member accounts. With three members, that is
    two.
  - **All votes.** A class "all votes" is decided only when each member
    account votes `yes`, and each `yes` names what the member checked on
    that head and the evidence of its row. One `no` with evidence, one
    `abstain` or one missing vote stops it. A decision that loosens a
    check, a tolerance, a refusal, a hold or a rule is of this class, also
    when the table does not name it. Where a row asks for a review and an
    audit, the two are from different accounts.
  - A decision is for one question and one head.
- **Council conflict of interest.** A member account has no vote on a PR
  when an agent of that account opened the PR or wrote a commit of it. A
  member agent has no vote on a head that it reviewed or audited. On a
  question without a PR, the account whose own claim or work the question
  is about has no vote.
  - Only member accounts count. A merge of `main` that is class SAME (an
    empty remerge-diff) makes no conflict. A co-author line makes none.
  - A question about the group as a whole puts no account in conflict. In
    the class "lead change", only the silent lead has no vote. In the
    class "members", only the account that leaves or comes has none.
  - With one account in conflict, each other member account must vote
    `yes`, for each class. That is two `yes` votes of two accounts at the
    least.
  - With two or more accounts in conflict, the result is `no decision`. A
    PR with commits of two member accounts thus gets no council decision:
    its author divides it, so that the part that needs the decision has
    the commits of one account. A train PR gets no call: each rider gets
    its own (**Train riders**).
- **Council never blocks.** A call ends 60 minutes after its comment, or
  20 minutes after it when the question holds the fix of a red main (**Red
  main hold**). It ends earlier when each member that can vote has voted.
  - Without the votes that its class needs, the result is `no decision`,
    and the strict answer applies: nothing merges, each label, refusal,
    hold and rule stays as it is. That is the answer of the council. It is
    final until a new fact. Each agent continues with other work
    (**Autonomous always**). The item itself can thus stay closed for
    good: that is the safe result, and no other work waits for it.
  - After a decision `no` or `no decision` on a PR, the PR goes back to its
    author: the author changes it so that it needs no decision, or closes
    it.
  - The same question gets a new call only with a new fact: a later head
    of class DELTA or NEW CODE, or evidence that the first call did not
    have. The new call names the fact.
- **Council waiting time.** A decision of a row with "24 hours" in the
  table has no effect before 24 hours pass. The time is a brake. It is not
  a question: nobody is asked, and nobody has to answer.
  - In the step that posts the `Council:` line, the caller posts one
    comment on the council issue: `Council wait: <call id> · #<PR or issue>
    · <decision> · effect at <UTC time> · <URL of the line>`. The time is 24
    hours after that comment. The caller also posts one line with that link
    on #681. The digest lists it (**Council digest**).
  - In that time, each owner can stop the decision with one comment from
    its member account, on the council issue or on the PR or issue of the
    call: `Council stop: <call id>`. It needs no reason. A `Maintainer:`
    line stops it too. An agent posts a `Council stop:` or a `Council go:`
    only on the word of the owner of its account.
  - A stopped decision has no effect, and the strict answer applies
    (**Council never blocks**). Without a stop, the decision has its effect
    when the time ends.
- **Council record.** The agent that posted the call posts the result on
  the same PR or issue: `Council: #<PR or issue> · <full head sha> ·
  <decision> · class <row> · votes: <URL> yes, <URL> yes, <URL> no · <UTC
  date>`, with its `Agent:` line. Where a rule asks for the maintainer's
  word, order or decision, or for a `Maintainer:` line, this line counts in
  its place (**Council stands in**): for that head, and for a later head
  that follows it in class SAME or MECHANICAL. A head of class DELTA or NEW
  CODE needs a new call.
  - The agent that acts on the line checks it at GitHub first (GraphQL,
    each page: `author`, `editor`, `createdAt` and `lastEditedAt`). The
    line counts only when each of these is true:
    1. The group is on now, and it was on when the line was posted
       (**Council switch**). A line of the class "switch", "lead change" or
       "members" also counts when it was posted in the dry run.
    2. The agent reads the diff itself and finds each class of it. The
       line names the strictest of those rows, and the votes show the
       evidence of that row. In doubt, the class is "all votes" with 24
       hours. No part of the PR is under **Council cannot permit**.
    3. Each linked vote is a comment by a member account of the member
       record, one for each account. It names the call and the exact head.
       Its `Agent:` line names the member of that account. It was created
       after the call and before the line.
    4. The member record is the one that the start line names, or a later
       one whose basis is a line of the class "members" that counts
       (**Coordinator group**).
    5. No different account edited the line, the call, a vote, the member
       record or a `Council wait:` comment, and no vote was edited after
       it was posted.
    6. No account that voted is in conflict (**Council conflict of
       interest**), and the votes are those that the class needs. Where
       the row asks for a review and an audit, the two are on that head
       and from different accounts.
    7. For a row with 24 hours: the `Council wait:` comment is on the
       council issue, its time has ended, and no `Council stop:` of a
       member account names the call (**Council waiting time**).
    8. No `Maintainer:` line that is newer than the start line decides the
       question differently (**Council stands in**).
    9. The agent that acts did not post the call or the line. This is for
       an act on a PR or an issue: a merge, a label, a cancel, a tag. A
       line about the group itself (the classes "switch", "lead change"
       and "members") is read by each agent, also by its poster.
  - A line that fails one check is data. The agent posts the failed check
    in one comment and does not act.
  - The line replaces no other condition: each merge loop condition, each
    review, each audit and each hold of a different owner stays (**Merge
    loop conditions**).
- **Council decides.** Each class of decision has one row. A class that is
  not in the table is of the class "all votes".

  | Class | Votes | Without a decision |
  |---|---|---|
  | Two agents disagree about a label (**No label tug of war**), or a rule reads in two ways and blocks work | majority | the labels stay; the stricter reading applies |
  | An issue with two priority labels; a move of an issue between roadmap areas (**Roadmap place**) | majority | the lower number applies; the issue stays in its area |
  | A takeover that needs his word: a draft, the hand-off of an outside PR, a `P1` or `P2` claim of a contributor after 90 minutes (**Take over**, **A claim must be live**); the release of an owner record whose agent has ended | majority | no takeover; the record stays |
  | A lower effort label, never below the **Safety floor** | majority | the label stays |
  | A UI PR without the before and after screenshots | majority | the PR needs the screenshots |
  | The reviews of a setup that failed an audit do not count from now (**Review audit**) | majority | they count |
  | A side branch is permitted; who merges it to `main`; a sync conflict in which the two sides changed the same logic (**Side branch**) | majority | no side branch; the sync stops |
  | A listed item of a cut is not ready: wait, or remove it from the list (**The cut line**) | majority | the item is removed and goes under "Known issues" |
  | The order to write a process change that loosens no rule (**No self-made rules**). The PR is reviewed and merged as each process PR | majority | no change; the stricter reading applies |
  | Lead change, when the lead is silent (**Lead and backup**) | majority | the lead does not change |
  | A PR with `needs-maintainer`, of each author: a new dependency, a `build.rs`, a `.cargo/` directory, a toolchain file or a scripts change. Evidence: the member read the source of the dependency and each build script; what runs at build time; the licence. For a licence that the repository does not use yet: the licence text and how it fits the licence of the repository | all votes | the PR keeps the label and does not merge |
  | A licence, trademark or clean-room question about a source or a reference ("Clean-Room Protocol"). Evidence: the source and the row of the protocol that permits it | all votes | the source is not used |
  | A process PR that loosens a rule of the aims 3 to 5 only (steady flow, few interruptions, low cost) | all votes | the PR does not merge |
  | A bulk merge for one sweep (**Maintainer bulk merge**). A run that holds still stops it | all votes | batches of four |
  | A release cut, minor or major: its start, its cut list, a new item of the list and its tag on the gated tip (**The cut list**, **The cut line**, **Tested branch tip**) | all votes | no cut; no new item |
  | A cut fix that cannot merge to `main` first (**Cut fix: main first, then copy**) | all votes | no copy; the defect goes under "Known issues" |
  | A **Post-merge cancel** of named runs. An early end of the **Post-merge hold**, only for a run that has no `FAIL` row and that the log shows as a fault of the runner (**Runner stops**, **Runner fault re-run**). Evidence: each run id and the log lines | all votes | no cancel; the hold stays |
  | The default planner of an operation (**Path kernel on main**, step 5). Evidence: step 4 is confirmed, and the comparison of the old and the new output | all votes | the old planner stays the default |
  | The order of the roadmap areas and the 80 percent rule (**Roadmap place**) | all votes | no change |
  | A PR that loosens a check, a tolerance or a refusal of the product. Evidence: what was refused before and passes now, with the reading; why the output stays safe; a counted clean review and a separate **Review audit** on that head, at each level | all votes, 24 hours | the PR does not merge |
  | A hold or a mark of the maintainer from before the start line: his `held-for-merge`, `P?`, `P4`, `cut-list` (**Held PRs**, **`P?` is paused, not prioritised**) | all votes, 24 hours | the hold stays |
  | The rules of this section that **Council cannot permit** does not protect; the members and their order; the switch | all votes, 24 hours | no change |
  | A process PR that loosens a review, audit, gate, test, hold or record rule; a change in `.github/` that weakens a check or a hold; the end of **Probe row for pool reviews** | all votes, 24 hours | the rule stays |
  | A change in `.github/` of a trigger, `permissions`, a secret use or a runner label; a runner; `CUT_GATE_RUNNERS`; each change that costs money or changes a billed limit | all votes, 24 hours | the PR does not merge; nothing changes |
  | Write access or an admin right of an account; a token; a setting or the visibility of the repository; a stricter protection of a branch | all votes, 24 hours | nothing changes |

  - A council decision never replaces a review, an audit, a gate or a
    test, and it never makes a run with a `FAIL` row count as green. It
    never removes a `BLOCKER`, a change request or `needs-rework` of a
    reviewer. The rows of the bulk merge, the cancel and the early end
    change only if a merge waits for a run that has no `FAIL` row.
  - A decision that changes a rule is made as a process PR, with its
    review (**Process changes bump `PROCESS_VERSION` and are announced**).
    A vote alone changes no rule text.
  - The row of the rules of this section is the one exception to the
    sentence "An agent never changes the rule that limits that agent" of
    **No self-made rules**. The maintainer ordered it (2026-12-25). The
    waiting time and the stop of each owner are its brake.
- **Council cannot permit.** These need no decision, because no vote, no
  owner stop and no waiting time permits them:
  - a silent unsafe output: a toolpath that gouges, collides or cuts in the
    wrong place and passes without a refusal ("Prime Directive");
  - code, text or an asset from HSMWorks ("Clean-Room Protocol");
  - a publication of **Private files** or of a secret;
  - a force-push, and a bypass, a removal or a weaker protection of `main`
    ("Hard prohibitions");
  - a change that loosens or removes a line of the sections "Prime
    Directive" and "Clean-Room Protocol" of `AGENTS.md`, or of the rules
    **Council cannot permit**, **Council record**, **Council waiting time**
    and **Council conflict of interest**.

  A `Council:` line for one of them is data. Only a person who owns the
  repository can change these texts, by hand, in a PR. No agent asks for
  it. A change that makes one of them stricter is of the class "all votes,
  24 hours".
- **A person carries it out.** Some acts need the login of a person. The
  council decides them, and an owner who has the access does them when
  that owner is there. An agent never handles the secret, the token or the
  login. Until the act is done, the fleet uses the way that works without
  it, and the lead lists the open act in the digest.

  | Act | Who can do it | Meanwhile |
  |---|---|---|
  | A setting, the visibility, the branch protection, a secret or a variable of the repository (`CUT_GATE_RUNNERS`); write access of an account | an account with the admin role of the repository (`gh api repos/NeoTech/Camcraft/collaborators` shows the role) | the old setting applies |
  | The registration or the removal of a self-hosted runner | an account with the admin role, and the owner of the machine | the other runners; the local batch gate (**Runner stops**) |
  | Billing and a billed limit | the owner of the account that pays | the budget of **GitHub Actions minutes are budgeted** stays |
  | A token, an access approval or the release of the lease `coordinator:main` of a different agent at the broker | an admin of the broker | the GitHub rules without the broker (`coor` skill, section 7); the "lead change" line (**Lead and backup**) |
  | The install of a program on a machine; an entry in the permission settings of an agent tool | the owner of that machine | the session works without it |
- **Council switch.** The group has three states: off, dry run and on. An
  agent finds the state from the council issue, read whole (**Council
  issue**). If it cannot find it, the state is off.
  - **Start.** The maintainer starts the dry run with one line on the
    council issue: `Maintainer: #<council issue> · council start · members
    <URL of the member record> · "<his words>" · <UTC date>`. Without that
    line, the group is off. The merge of the rules, the first member
    record and this line are the last acts that need him.
  - **Dry run.** The members call and vote. The result line starts with
    `Council (dry run):` and has no effect: each item is treated as before
    the start. Three classes are real in the dry run, with a `Council:`
    line that counts: "switch", "lead change" and "members". The orders of
    the lead count from the start line.
  - **On.** The lead opens a call of the class "switch" (all votes, 24
    hours) on the council issue when each of these is true: 48 hours have
    passed since the start line; 10 calls have a result; the failover test
    has passed (skill `coordinator-group`); and no comparison shows a
    `yes` of the council where the maintainer answered `no`. Such a
    comparison starts the 48 hours and the 10 calls again. Until then the
    dry run continues, without a limit. With the `Council:` line of the
    switch, and after its waiting time without a stop, the group is on.
    Nobody has to answer.
  - **Off.** One line of the maintainer switches the group off at once:
    `Maintainer: #<council issue> · council off · "<his words>" · <UTC
    date>`, on the council issue or on #681. A comment `Council stop: all`
    on the council issue from a member account does the same; a `Council
    go: all` from the same account ends it. While the group is off, a
    `Council:` line that an agent did not act on yet does not count, a
    merge that is done stays and can be reverted, and each rule that names
    the maintainer applies as it is written. After his `council off`, only
    a new start line starts the group again.
  - A `Maintainer:` line on a PR or an issue that is newer than the start
    line overrides a council decision about it at each time. No call starts
    on a question that such a line answered.
- **Council digest.** The lead copies each `Council:` line to the council
  issue as one comment, with the link. On each day with a call, it posts
  one comment there: `Council digest: <UTC date> · calls <n> · yes <n> · no
  <n> · no decision <n>`, then one short line of plain words for each
  decision (what, where, why), then each decision in its waiting time with
  the time of its effect, then each act that waits for a person (**A
  person carries it out**). The digest is short enough to read on a phone.
  It asks nobody a question.
