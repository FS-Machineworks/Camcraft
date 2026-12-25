# 8879 - an older file with a turned part asks its pattern folders

## #8879 - `checked()` scans the document's turned models, not only the setup

**What was decided.** `pattern::checked()` (the one rule behind the save
statement and the load question of #8412) is now true when the folder's
setup holds the part turned **or** any non-fixture model of the document
has a turned `transform_of.rot`. The scan follows the scope of the live
turn: a turn of any part asks each folder, once too many included (pinned
by `a_folder_with_a_member_of_another_part_remembers_the_turn`). A fixture
is excluded: its turn is workholding, and #8605 asks the operations on a
turned fixture by name (`left_behind`).

**Why.** The load question of an older file could only find a turn of the
setup alignment (`SetupDef::part_alignment`). A part turned by its own
model transform loaded with no note, and copy 2 of a non-hole operation
posted outside the turned part (the measured rows of #8879: `max_x=42`
and `max_x=82` on a silent `Ok` post). The `SrcRef::Stock` row decides
the scope: the stock names the stock entity, never the turned model, so a
member-source reading of `checked()` would miss it unless it resolved
stock to part. The document scan covers `Entity`, `Stock` and `Selection`
with one rule and no list of source kinds.

**What was considered and dropped.**

- A member-source scan (only the models the folder's operations cut):
  dropped, it misses the stock row and needs a stock-to-part resolution
  the review state does not have.
- Including fixtures in the scan: dropped, a fixture turn is not the
  part's turn (#8605 owns that question and asks by name); including it
  would ask twice on every fixture turn.
- The DXF profile gap: `MoveSketch` marks the folders when it turns a
  profile, but a sketch is not a model (`model::is_model`), so an older
  file with a turned profile and no statement still loads without the
  question. Out of this issue's "Done means" (cut models); filed as its
  own issue so this P1 stays a one-function change for its two counted
  reviews.

**What it would cost to change later.** Narrowing the scan to the members
of each folder would stop the over-ask (a folder of an un-turned part in
a document with a turned part asks once at the load). Over-asking is the
safe direction (the post waits, nothing posts wrong); narrowing it is a
behaviour change with its own test rows, never a silent edit of this one.