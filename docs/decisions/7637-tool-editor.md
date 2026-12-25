## #7637 - One tool editor over the whole library window

**Decided:** An open tool or holder takes the whole window. One Apply lands the
numbers, the tool number, the holder and the name as one undo step, or nothing.
Leaving the editor applies the edits, or the editor stays with the reason. Only
Revert, and Cancel of a new tool, drop them. New tool uses the same editor.

**Why:** The holder had an Apply of its own and was lost on the way out
(#8275). A question at each way out stops the work; an applied edit can be
undone.

**Dropped:** the question "Keep editing or Discard" of #8275, the rail of tools
beside the editor, and the guided builder with its four steps: the editor has
its rows with the drawing beside them.

**To change later:** The rule is one function, `leave::ask`. The table test
`tool_library_ways_out` names each way out.
