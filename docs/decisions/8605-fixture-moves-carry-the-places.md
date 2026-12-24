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

**One lookup of the part in a stock** (`turn_places/bodies.rs`, `Part`). The
move of a body, the paste and the load of an older file ask the same function.
There were two before: the one of the moves saw a tagged part, and the one of
the paste and of the load did not. So a Drill on the stock that was pasted, or
loaded, while its part had the tag was beside the part after the untag.

- The part of a stock is the model that it is made from; else the only part of
  the document, as `MoveModel` reads it; else the only tagged body that stands
  in the stock. When no part without a tag stands in the stock, a tagged body in
  it is the part: a small body beside the stock does not hide it.
- A tagged body that only reaches into the stock is not proof of the part: an
  imported vise can sink into the block that it holds. Its move carries nothing,
  and the operations on the stock ask for a check.
- An operation can have a face of the stock as its source. It cuts the part in
  that stock too.
- A copy on the clipboard remembers its part. A tag, a turn or a move before the
  paste cannot hide it.
- When no body shows that it is the part (the tagged part has left its stock or
  stands out of it, or two tagged bodies stand in it), nothing is carried. Each operation with stored
  places on that stock asks for a check (`LOOSE`) when such a body moves. A vise
  or a plate that CamCraft made is never such a body, and nothing asks while a
  part without a tag stands in the stock.

**Which fixture marks the folders**, from the review: each
tagged body, but not a vise or a plate that CamCraft made and that no operation
cuts. The first rule asked if an operation cuts the body now. An operation on
the clipboard is not in the document, and its folder then forgot the turn. The
cost is one question when an imported vise turns.

**A project of an older version**, from the review. The file does
not say that the part was moved after its holes were stated, but the holes are
then on no hole of the part. A hole of a different size or height at the same
centre is not its hole: the drill would be on the wrong hole, or too deep. So
the load reads the holes of an operation whose
part does not lie as imported, and asks once when one of them is on no hole of
the part. Its pattern folder asks for the direction too. A save of this version
states that the holes follow, so a hole that the user typed beside the part's
holes, or whose size or depth the user changed, is asked about one time, in an
older file only.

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

**Not covered.** In such an older file, other places (a start point, a seed
point): nothing in the part shows if they are right. A turn that put an equal
hole at the old place shows nothing either. A vise or a plate that
CamCraft made, turned while the only operation that cuts it is on the
clipboard: its folder does not ask. A turn of a fixture that an operation cuts
asks for the folders of all setups, one time too many for a folder of a
different part.

**Cost to change later.** Small: one type, three users.
