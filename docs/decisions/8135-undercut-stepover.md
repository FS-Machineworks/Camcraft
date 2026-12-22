## #8135 - A Slot Undercut refuses a stepover that leaves a strip between two passes

**Decided:** The limit is the width that the head cuts in one pass, at each height of the material (`undercut_reach`). A T-slot or keyseat cutter: its diameter. A dovetail: the narrowest width of its head in the material, at the top of the flank or at the flat inside its corner radius. A lollipop: the widest width of its ball in the material. The widest gap between two passes is the smaller of the stepover and the shift to the wall, so a slot that is too narrow for a strip still takes each stepover. A saved Slot Undercut that is refused now, or that has a new note, reads Stale one time.

**Why:** Past that width a strip stands from the floor to the roof. On a dovetail a wedge stands under the roof before the wide end of the head loses contact.

**Lollipop:** a ball has no flat, so each stepover leaves ridges and no limit makes the floor clean. Up to its diameter the operation generates, and a note names ridges higher than a tenth of the ball radius.

**Dropped:** The head diameter for each cutter: it leaves wedges beside a dovetail. A refusal of each lollipop with more than one pass: it refuses a usual groove. A lower ridge limit for the ball: the finish is the choice of the user, and no public number is a law. A new default stepover from the tool: the maintainer decides that.

**Change later:** `undercut_step_limit` is the one place for the limit. #8127 has the same refusal text for the Face; its `within_reach` can replace the text here after both merge.
