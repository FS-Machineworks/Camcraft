## #9034 - a fixture drawn in the part or in the uncut stock holds the post

**What was decided.**

1. The overlap test of a fixture and a body reads the crossings of their
   facets, not only the centre of each facet. Where two facets cross, a
   point under both of them must be in both bodies and clear of each
   surface. The old test at the centres stays, so nothing that it found is
   lost.
2. A move that puts steel in the work still warns and lands (#582). The
   post is refused, with the gate kind `fixture_in_work`.
3. The stock is judged only while it is whole: nothing ahead of the setup
   cut it, and the setup does not take it over. A clamp on a face that an
   earlier operation cut is in the declared block and clear of the real
   material.
4. The part is judged in each setup that has operations, if it shares
   space with the stock box of that setup. A model that the user marked as
   raw stock only is not a part (#1094): a jaw may stand where an earlier
   setup cut the casting away.
5. A known import error of one of the two bodies adds to the contact
   allowance of 0.05 mm. An error that nobody knows adds nothing.
6. There is no word that confirms the overlap and lets the job post. A user
   whose vise is drawn closed on a nominal part, so that a jaw goes into it
   by more than the allowance, opens the jaw or moves the fixture to where
   it stands on the machine. An own stock is the user's word for the seat
   (`seat_check`), not for steel in the material.
7. A fixture or a body that is not a closed mesh cannot be judged. If its
   box overlaps the other box, the gate says that the pair is not judged.
   This does not hold the post: an imported vise is often an open mesh, and
   each toolpath is still judged against its box.

**Why.** The Prime Directive says that a result that a check finds unsafe
must block the post. #582 chose a warning because the gate still judges
each toolpath against the steel. That reason fails here: steel that is
drawn 7 mm down in the stock is 7 mm higher on the machine, so each verdict
read it in the wrong place. The clause for carried stock (#321,
`fixture_carried`) is a refusal already, and #8305 holds steel in the stock
whatever else carries the part.

**What was dropped.**

- A refusal of the move: a user drags a fixture through the work on the way
  to its place.
- A warning at the post only: the issue is about a job that posts with
  nobody told.
- More sample points on each facet: each number of points has a bar that is
  between them.

**Limits.**

- An open mesh has no inside, so an overlap with it is named and not held.
- Two curved faces that overlap by little more than 0.05 mm on a large
  radius can stay unseen.
- After a cut in the setup, or in the same hold before it, only the part is
  judged, not the stock that is left.

**Cost to change.** Small. The refusal is one line in `posting.rs`, and
the rules for what is judged are in `fixture_in_work.rs`.
