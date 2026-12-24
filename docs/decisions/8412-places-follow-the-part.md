## #8412 - The places of an operation follow the part when it turns

**Decided.** A turn, a flip, a move of the part, a move of the operation to another setup, and a paste after a turn carry the places that the operation stores in the setup frame, in the same undo step. What cannot follow safely is refused by name.

| Stored place | What occurs |
|---|---|
| Holes of a Drill, Bore or Thread | Each hole that recognition finds at its place moves with the part. The order and the chosen subset stay. When one hole cannot follow (a sideways turn, a blind hole or a counterbore after a flip, a place that is on no hole), the operation is refused at generation and at the post until the holes are picked again |
| Start point, exit point, tab of a contour, slot ends, centre of a Circular, start hole of a Wire Contour | Move with the part. A point with no height refuses a sideways turn |
| Action point of a Plasma, Laser or Waterjet Profile | Moves with a turn in the plane. A flip is refused, because the stretch would lie on the other side of the point |
| Probe target, electrode position, typed entry hole, sheet tabs at a position, corner reliefs of one corner, ends of a followed edge, wire tabs and matching points | The turn is refused until the user clears them |
| Tilted plane | Its origin is a place of the document, not of the setup: each aligned setup refuses a tilted operation, so the plane is used only on the part as modelled. No turn, setup move or paste shifts it. A move of the part itself does, by the same distance |
| Axial window of a Rotary Guided | A turn or a move is refused until the user clears it: its two stations count along the axis from the work offset, so the operation would cut another stretch of the part |
| Stated axis of a Rotary Contour, Parallel, Offset, Flow or Guided | Stays: it is the rotary line of the machine, not a place on the part. A part that does not lie on it is refused at generation |
| Each place on a DXF profile | Stays at its place on the profile. The profile lies on the stock and does not turn with the part. So the place stands still where the stock does, and it moves where a turn or a move of the part puts the stock at another place. When the stock would have no flat top face, the turn is refused until the user clears the place |
| A fixed height | Stays as given. It is a number of the setup (a height above its work offset), not a point that was picked on the part. A height that reads a face, the part or the stock is resolved again at generation |
| The direction of a pattern folder | Stays, because it can be the pitch of whole parts on the table. Copy 1 goes with the part, and the simulation judges copy 1 only, so no check finds a copy that misses its hole. So a change with a turn puts a review note on each member of a folder that can make more than one copy, also when the folder or a copy is switched off. The note holds the post until the user marks each member as reviewed. No edit clears it: four times, a rule that read an edit of the directions as the answer let an old direction pass. A move with no turn asks nothing. The folder itself remembers the turn (`direction` in the file), because an operation can be out of it during the turn, and a folder of one copy asks nothing. While it does, each change of its pattern or its members puts the note on every member again. The review of a member that has the note clears the folder, but not while a row of the grid has only one copy, because no copy shows that direction yet. The review is refused by name while the program does not show the copies: the folder or the operation is suppressed, the copies in a direction are off, or the operation is in a different setup. So a copy that comes back cannot have the old direction with no note. A turn of a part itself marks the folders of all setups: that can ask one time too many, and never one time too few |

**One frame for each operation.** `Frame::of` names the frame in which the places are stated: the document (a tilted plane), the face of the stock (a DXF profile), or the setup (all others). The turn, the move of the part, the move to another setup, the paste and the load read it there. `frame_table_tests.rs` has each kind of stored place against each of these five actions. `carry_points` lists each kind of operation with no wildcard, so a new kind does not compile until it says if it stores a place.

**Older projects.** A file does not say how the part lay when a place was given. A list can also name a different hole of the same size after a turn: on a symmetric part, each old place is on a hole, and a check against the model finds nothing. So a save now states `places_follow` for each operation of a turned setup that stores places. An operation without it waits for one review before the post. An older version drops the key at its next save, so a turn that is made there is found again. A part that lies as modelled adds no key and asks nothing. An operation on a DXF profile is asked too: a turn in an older version could move the stock and leave the place behind. The file does not say if the stock moved, so the question is also asked where it did not.

**Why.** The Drill kept its old places after a turn, generated with no warning, and posted holes 37.5 mm outside the blank.

**Dropped.**
- To detect all the holes again after a turn: it also drills the holes that the user left out.
- To ask for a review only where an old place misses the holes: it is silent on a symmetric part.
- To turn the direction of a pattern with the part: it is wrong for whole parts on the table, and silent.
- A new file version: the key does not change what an older version cuts, and a version step locks that version out.

**Not covered.** A project where an older version moved the model itself (`MoveModel`), with no alignment in the setup: the file has no sign of it. A pattern folder in a project where an older version moved the model itself: the same. (A folder in a turned setup of an older file asks once.) A turn of a DXF profile itself (`MoveSketch`) does not mark a folder, as on `main`. A move of a DXF profile itself (`MoveSketch`) leaves its start and action points at their numbers, as on `main`.

**Source.** The core (`commands/turn_places.rs` and `turn_places/`) and most of its tests are the work of `qsmits`, from the branch that the issue names. This change adapts it to `main` and adds the action points, the key for older projects and the paste.

**Cost to change later.** Small: one table of kinds in `carry_points`, and one key in the operation record.
