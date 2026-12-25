## #8964 - A coordinator group with a deciding council

**What was decided.** The process gets a coordinator group: one coordinator
for each account that the roster record names, with one lead (the holder of
the lease `coordinator:main`) and a recorded backup order. The group votes
on GitHub on the classes of decision that `docs/process/roles.md` **Council
decides** gives to it. A `Council:` line then counts where the rules ask for
the maintainer's word. The group is off until the maintainer switches it on
with a `Maintainer:` line on #681. The maintainer ordered the change on
2026-12-25 ("We can draft the use a group of coordinators that uses council
to determine on decisions that normally would end up here and block the
fleet"; "so mkinney and quintin can run a coordinator").

**Why.** Each decision of the maintainer waited for one person, and the
fleet stopped when the maintainer session stopped. A rough count from
GitHub: 107 `ASK:` comments since 2026-12-18, 43 with a later `Maintainer:`
line, and a median wait between 2 and 65 hours by class.

**Choices taken (the recommended option each time).**

- One vote for each account, not for each agent. GitHub shows the account
  of a comment, not the agent, so only an account can be proved.
- The votes are comments on GitHub, not `coor` lines. GitHub is the record,
  and the merging agent can check the author and the edits with GraphQL.
- Two kinds of count: a majority for a question that loosens nothing, and
  all votes for a question that loosens a check, a tolerance, a refusal or a
  hold.
- A member account that wrote the PR has no vote, and then each other
  member must say `yes`.
- A time limit of 60 minutes (20 for a red main). Without a decision the
  strict answer applies, so that a silent member never blocks and never
  loosens.
- These stay with the maintainer: secrets, tokens and admin rights; money
  and CI triggers; licence, trademark and clean-room; the private files;
  repository settings; the rules, the switch and the members of the group;
  each loosening of a rule that guards the aims 1 and 2; a
  `needs-maintainer` PR of an outside author; his own holds; a major cut;
  the default planner (step 5 of **Path kernel on main**); a post-merge
  cancel.
- A lead that is silent but still holds the lease is replaced by a call of
  the class "lead change". Only an admin can release the lease of a
  different agent at the broker, so the rule gives the new lead a second
  sender check (the `Council:` line) until an admin releases the lease.
- `.claude/PROCESS_VERSION` is not changed in the PR: the merger bumps it
  (**Process changes bump `PROCESS_VERSION` and are announced**).

**Considered and dropped.**

- A group of 3 or 5 agents from two accounts: dropped after the maintainer's
  word that each account can run a coordinator. One member for each account
  makes each vote provable.
- Substitutes for a member in conflict: dropped. With one member for each
  account there is no second provable voter of that account.
- Votes on the `coor` channel with the `coor council` command: dropped for
  decisions. The replies are private to the seeker and leave no record that
  a merging agent can check. The open council stays as advice.
- A council that can cancel a post-merge run or end the **Post-merge hold**
  early: dropped. These guard the gate (aim 1).
- A council that decides its own rules or members: dropped (**No self-made
  rules**).

**Open choices for the maintainer** (the PR body lists them): a minor
release cut by the council with all votes; a new dependency or a `build.rs`
of a collaborator author with all votes; a bulk merge that lifts only the
cap of four; the time limits; the length of the dry run.

**Cost to change later.** The rules are in one section of
`docs/process/roles.md` and one skill. The other files only cite them by
name. One `Maintainer:` line (`council off`) ends the group at once, without
a PR. A removal of the section needs one process PR.
