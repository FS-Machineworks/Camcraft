## #8606 - Verify also runs the checks that only a post made

**Decided.** The `verify` of MCP and of scripts reads `posting::verify_report`:
the program gate, and then the checks that the document's own post makes when
it writes a file. These are one work offset for two placements
(`shared_offset_word`), and a post that does not serve the machine kind or an
operation of it (`post_serves`).

**Why.** The gate judges the program. Which file holds which setup, and the
script that writes it, are known at the post. So `verify` answered `ok: true`
for a program that the document's own post then refused.

- The files are grouped as the post groups them: by machine and post, one for
  each setup, or one for each operation. Two placements in two files are no
  problem.
- Each check is the function that the post calls. There is no second copy of
  a rule.
- A post script that cannot be read, and an Agie Wire EDM job of more than one
  mount, come as `program_plan`.

**Dropped.**
- To put the checks in `verification_report`: each post reads that gate, also a
  post with a script that the caller names. A shared offset would then stop a
  post that writes one file for each operation, where it is no problem.
- To make a post and throw the text away: `verify` would simulate the stock
  one more time.

**Not covered.** `verify` has no post argument. A post that a caller names in
the `post` call is judged by that call only.

**Cost.** `verify` reads each post script one time more.
