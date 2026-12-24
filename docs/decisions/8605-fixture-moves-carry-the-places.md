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

**An operation on the stock** follows also, from the review. Its
places belong to the part in the stock, so the fixture command does what
`MoveModel` does: a stock made from the body, and in a document with no other
part each stock that the body stands in. The holes go along where the stock
shows them, and else the user picks them again. A vise or a clamp touches the
stock from outside, so it is the part of none. A vise that is drawn into the
stock counts as the part: one question too many is better than a hole beside
the part.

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

**Which fixture marks the folders**, from the review: each
tagged body, but not a vise or a plate that CamCraft made and that no operation
cuts. The first rule asked if an operation cuts the body now. An operation on
the clipboard is not in the document, and its folder then forgot the turn. The
cost is one question when an imported vise turns.

**A project of an older version**, from the review. The file does
not say that the part was moved after its holes were stated, but the holes are
then on no hole of the part. So the load reads the holes of an operation whose
part does not lie as imported, and asks once when one of them is on no hole of
the part. Its pattern folder asks for the direction too. A save of this version
states that the holes follow, so a hole that the user typed beside the part's
holes is asked about one time, in an older file only.

**Not covered.** In such an older file, other places (a start point, a seed
point): nothing in the part shows if they are right. A vise or a plate that
CamCraft made, turned while the only operation that cuts it is on the
clipboard: its folder does not ask. A turn of a fixture that an operation cuts
asks for the folders of all setups, one time too many for a folder of a
different part.

**Cost to change later.** Small: one type, three users.
