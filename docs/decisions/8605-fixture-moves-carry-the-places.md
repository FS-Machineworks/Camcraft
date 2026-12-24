## #8605 - A fixture command carries the places of the operations on the body

**Decided.** The commands that move a tagged body (a move, a turn, a locate, a
place on a plate, an edit of a plate or of a mod-vise jaw) carry the stored
places of the operations that cut the body, and mark the pattern folders as
turned, in the same undo step. This is what `MoveModel` does since #8412. What
cannot follow is refused by name.

`BodyMoves` is the only code that writes such a pose, and it makes the carry
when it is made. So a new fixture command has the carry without a call of its
own.

**Why.** A part could be tagged, turned and untagged. The Drill kept its old
hole places, and the post had a copy beside the part, with no message.

**Also here, from the review of #8431.** A stored review of a pattern folder
whose rotation is not a unit rotation (a damaged file) counts as no review, and
the folder asks again. All zeros read as "no turn" against each state.

**Dropped.**
- To refuse the tag on a body that an operation cuts: a soft jaw is cut in one
  setup and holds the part in the next.
- To store the pose at the tag and to compare at the untag: a tagged body can
  still be generated and posted, so the answer comes too late.
- To store the pose with each operation and to hold the post when it differs:
  it covers each later command also, but it gives a hold where the holes can
  go along, it needs a new key and a rule for older files, and the places that
  are written are the same in all commands of today.

**Not covered.** A project where an older version turned a tagged part: the
file has no sign of it. A turn of a fixture that an operation cuts asks for the
folders of all setups, one time too many for a folder of a different part.

**Cost to change later.** Small: one type, three users.
