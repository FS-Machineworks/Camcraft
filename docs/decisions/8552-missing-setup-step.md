## #8552 - The refusal of a row in a missing setup names a step that works

**Decided.** The refusal of an entry, a pattern folder and a profile whose
declared setup is not in the document names a step that the user can do:

- an entry: "suppress the entry, or delete it and add it again";
- a pattern folder: "delete the pattern folder (its operations stay) and make
  it again";
- a profile: "delete the profile and import or draw it again".

The refusal for a setup name with a control character names the same steps.
`DeclaringRow` in `crates/app/src/posting_review.rs` holds the three texts.
The text of an operation stays: `SetOperationSetup` moves an operation, also
out of a setup that is not there.

**Why.** The old text said "move the entry to a setup that is". No command
moves one of these three rows. #8552 permits a true text or a new command.
The text is the smaller change, and each named step has a command today.
`crates/app/tests/mcp_open/missing_setup/way_out.rs` does each named step
(for an entry, the suppression) and then posts.

**Considered and dropped.**
- A command that moves an entry, a folder or a profile to a different setup:
  dropped here. Only an edited file or a file of an older version has such a
  row, and the command needs its own rules (the members of a folder, the place
  of a profile on a different stock).
- "Suppress the pattern folder" as a step: dropped. It ends the refusal, but
  the program then has no copies.

**Cost to change later.** Small: a move command changes one text for each row.
