## #8964 - A coordinator group with a deciding council

**What was decided.** The process gets a coordinator group: one coordinator
for each account that the roster record names, with one lead (the holder of
the lease `coordinator:main`) and a recorded backup order. While the group
is on, it stands in for the maintainer in each rule that names him
(`docs/process/roles.md` **Council stands in**). The members vote on GitHub,
and a `Council:` line counts where the rules ask for the maintainer's word.
No class of decision waits for the maintainer.

The maintainer ordered the change on 2026-12-25. His words:

- "We can draft the use a group of coordinators that uses council to
  determine on decisions that normally would end up here and block the
  fleet. So we wanna get rid of me."
- "so mkinney and quintin can run a coordinator"
- "nothing should stay with me" (about 10:47Z, his answer to the question
  what stays with him in PR #8966)

**Why.** Each decision of the maintainer waited for one person, and the
fleet stopped when the maintainer session stopped. A rough count from
GitHub: 107 `ASK:` comments since 2026-12-18, 43 with a later `Maintainer:`
line, and a median wait between 2 and 65 hours by class.

**Choices taken (the recommended option each time).**

- One vote for each account, not for each agent. GitHub shows the account
  of a comment, not the agent, so only an account can be proved.
- The votes are comments on GitHub, not `coor` lines. GitHub is the record,
  and the acting agent can check the author and the edits with GraphQL.
- Two kinds of count: a majority for a question that loosens nothing, and
  all votes with evidence for each question that loosens a check, a
  tolerance, a refusal, a hold or a rule. A class without a row is "all
  votes".
- A loosening of a check, a tolerance or a refusal of the product also
  needs a counted clean review and a separate review audit on that head.
- A member account that wrote the PR has no vote, and then each other
  member must say `yes`.
- A time limit of 60 minutes (20 for a red main). Without a decision the
  strict answer applies and is final until a new fact. No item "waits for
  the maintainer".
- A waiting time of 24 hours between the decision and its effect for the
  hardest classes: a loosening of a check, a tolerance or a refusal of the
  product; a hold of the maintainer from before the start; the rules,
  members and switch of the group; a loosening of a review, audit, gate,
  test, hold or record rule; CI triggers, permissions, runner labels and
  money; access and repository settings. It is a brake, not a
  question: each owner of a member account can stop the decision with one
  comment, and nobody has to answer.
- Fixed prohibitions that no vote can permit (**Council cannot permit**):
  a silent unsafe output; code, text or an asset from HSMWorks; a
  publication of the private files or of a secret; a force-push; a bypass,
  a removal or a weaker protection of `main`; and a loosening of the
  sections "Prime Directive" and "Clean-Room Protocol" or of the rules
  **Council cannot permit**, **Council record**, **Council waiting time**
  and **Council conflict of interest**. Only a person who owns the
  repository can change those texts, by hand. The review of the second
  head showed that three votes could else empty the prohibitions from the
  side (a change of the rule that says what a refusal is). This is
  stricter than the first plan, which gave such a change to the council
  with 24 hours.
- A different merge during a red `main` is not of the council: the fix
  comes first (**Red main hold**). An early end of the **Post-merge hold**
  is only for a run without a `FAIL` row that the log shows as a runner
  fault.
- One place for the state: the one open issue "Council log" of the account
  `NeoTech` (**Council issue**). Each reader reads each page of it and of
  #681. A state that cannot be read is off. The members are in a record of
  their own (`Council members:`), not in the roster record, so an addition
  to the roster does not change the group, and a new member list counts
  only by a `Council:` line of the class "members".
- The agent that acts on a line did not post it. A review and an audit
  that a row asks for are from different accounts. A member also sends its
  vote on `coor`, so that the caller can compare the `from` id.
- A `Maintainer:` line that is newer than the start line overrides the
  council. A hold or a line of his from before the start is a decision of
  the time before the group, and the council can decide it again (all
  votes, 24 hours).
- Acts that need the login of a person (**A person carries it out**) are
  decided by the council and done by an owner who has the access. The
  repository showed on 2026-12-25: it belongs to a user account, the
  account `NeoTech` has the admin role, and the accounts `mkinney` and
  `qsmits` have the write role. Thus only the owner of `NeoTech` can change
  a setting, a secret, a variable, the branch protection, a runner
  registration or the access of an account. Who is an admin of the broker
  is unknown from the repository.
- The dry run starts with one `Maintainer:` line (`council start`). The
  group switches on by itself after 48 hours, 10 calls and a passed
  failover test, by a call of the class "switch" with its waiting time.
  The classes "switch", "lead change" and "members" are real in the dry
  run. A `yes` of the council where the maintainer answered `no` starts
  the count again.
  The merge of the PR and the start line are the last acts that need the
  maintainer. He keeps the possibility: a `Maintainer:` line overrides, and
  `council off` works.
- A lead that is silent but still holds the lease is replaced by a call of
  the class "lead change", in which only the silent lead has no vote. A
  newer "lead change" line comes before the lease in the sender check.
  Only an admin of the broker can release the lease `coordinator:main` of a
  different agent (a token with the role `coordinator` can release other
  leases, not that one), so the new lead works without the lease.
- The rules that name the maintainer keep their text. One general rule
  (**Council stands in**) covers them, with a pointer in the places where a
  reader would miss it.
- `.claude/PROCESS_VERSION` is not changed in the PR: the merger bumps it
  (**Process changes bump `PROCESS_VERSION` and are announced**).

**Considered and dropped.**

- The first head of the PR kept a list of classes with the maintainer
  (secrets, money, licence, the rules of the group, each loosening of a
  safety rule, his holds, a major cut). Dropped on his word "nothing should
  stay with me". What remains is the fixed prohibitions and the acts that
  need a login.
- A group of 3 or 5 agents from two accounts: dropped after his word that
  each account can run a coordinator.
- Substitutes for a member in conflict: dropped. With one member for each
  account there is no second provable voter of that account.
- Votes on the `coor` channel with the `coor council` command: dropped for
  decisions. The replies are private to the seeker and leave no record that
  an acting agent can check. The open council stays as advice.
- A switch to "on" that needs a `Maintainer:` line: dropped, because the
  dry run must not need him.

**Risk, in plain words.** With the group on, three agents (or two, when the
third account wrote the PR) can merge a change that makes a check of the
product weaker, or change their own rules, and no person has seen it. The
brakes that remain: the review and the audit of each PR, the gates and the
post-merge run, the evidence in each vote, the 24 hours for the hardest
classes, the stop of each owner, the fixed prohibitions, and the off
switch.

**Cost to change later.** The rules are in one section of
`docs/process/roles.md` and one skill. The other files only cite them by
name. One `Maintainer:` line (`council off`) or one `Council stop: all`
ends the group at once, without a PR. A removal of the section needs one
process PR.
