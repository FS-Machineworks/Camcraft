## #8772 - a cut with no part names the gouge check that did not run

**What was decided.** A program with no judged part still posts. Facing
plain stock is normal work, so the post does not refuse. It carries one
line, the same sentence in Issues, and the Collision check reads "partly
checked": "No part to check against: the gouge check did not run".
Deleting the last part of a program that still has an operation says
"it was the last part, so the gouge check will not run". The delete
still happens. A model an operation or a from-model stock names is
still refused (#5860). A raw-stock-only source that leaves no other
body is still a refusal (#1094), not this note.

**Why.** Stock simulation with no model finds no gouge cell, and that
clean reading was counted as a verdict. After the part was deleted, a
face that had been refused posted with `not_judged` empty. The existing
test `a_judged_program_posts_exactly_as_before_with_no_line` stated that
silence. The issue's proposal is the repair: name the check, do not
refuse. This behaviour is not on the maintainer's short list in
`docs/process/roles.md`, so the recommended option is taken here.

**Considered and dropped.**
- *Refuse every program that has no part.* A face of a box with no
  model is ordinary work. The issue says the post goes out.
- *Ask the maintainer which option to take.* The choice is a product
  behaviour outside the short list. No agent asks about those.
- *Reuse "stock sim did not judge this program".* The sim did run. It
  had no part to compare with, which is a different fact.

**Cost to change later.** One sentence (`posting::NO_PART`), the clean
arm of `judge_clause`, the Collision and Issues readings of that
sentence, and `last_part_loss` on the three deletes.
