## #8275 - the tool editor's footer Apply writes every draft, and leaving asks first

**Decided.** The footer's Apply in the tool library editor queues, after the
form's steps and before a rename, the command of each draft that holds
unapplied edits: the holder (the same `SetToolHolder` as Apply holder, or the
same `SetToolProfile` as Apply profile when the drawn outline differs), the
body (the same `SetToolBody` / `SetLatheToolBody` as Apply body) and the
component stack (the same `SetStack` as Apply stack). The editor's whole Apply
runs inside one history group, so it is one undo step, as the footer's hint
already said. Cancel, the way back, the rail's list row and the window's close
button go through one question while `State::unapplied_drafts` names a draft:
it names each draft, "Keep editing" (and Escape) keeps them, and only the
confirm, which names the tool ("Discard <tool>"), drops them. A clean editor
leaves at once, as before. The rail refuses to open another tool while any
draft holds edits (it read the form only), and names the drafts.

**Why.** The report (#8275): a holder picked in the list was lost on the
footer's Apply and on the close, without a word, so the collision check read
the plain holder cylinder. The group buttons stay; the footer now lands what
the editor shows. One group keeps the hint "Apply is one undo step" true.

**Dropped.**
- Removing the group buttons (Apply holder, Apply body, Apply stack): a wider
  UI change (#6301's footer work); they still land one draft alone.
- An "Apply" answer in the question: a refused Apply would then have left the
  editor and lost the drafts. The question offers Keep editing or Discard; the
  footer's Apply stays one click away.
- Rolling the whole Apply back when a later step is refused: the editor already
  stops at the first refusal and keeps what landed (`run_library_tool_apply`);
  this keeps that rule, now inside the one undo step.

**Changes #4370's line** "Steps that already succeeded stay separately
undoable": the steps of ONE Apply click now fold into one undo step (one undo
takes back the form edit, the number, the holder and the rename of that click
together). An earlier Apply click is still its own step, so #4370's case (a
refused number, then a corrected Apply with the rename) still undoes the
rename alone.

**Order when two drafts set the body.** Holder, then body, then stack (the
order of the groups on the Tool tab). A stack derives the holder body, so a
stack draft applied with a holder draft wins, as two clicks in that order did.

**Cost to change.** Small: the steps are built in `State::unapplied_draft_steps`
(`state_tool_drafts.rs`) and the question is `tool_library_dialog/leave_prompt.rs`.
