## #8329 - A fixture modelled over a gap holds the post

**Decided:**

1. **A gap is held in every setup**, also in one with its own stock (the maintainer session's answer of 2026-12-23 on
   the issue). *Why:* the issue shows the same silent cut there. *Dropped:* only setups that take over stock, as #8305
   does for the seat of the part.
2. **Who is judged:** each fixture with its underside under the stock box of the setup, and then each fixture that one
   of these stands on. A strap clamp, a soft jaw, a mod vise jaw and a lathe chuck are bolted or clamp from above: they
   are not judged as the upper one. *Dropped:* `who_carries` of #8305, so that this fix does not wait for it. The
   question here is smaller: does this steel stand on something.
3. **Faces, not boxes.** The underside is read against the faces of the lower fixture that point up, over the area that
   they share. *Dropped:* the top of the box. A stud on an imported base then made a wrong gap, or hid a real one. An
   upper fixture with no flat underside is read by its box in plan.
4. **The lowest fixture stands on the table.** With no fixture under it there is no gap. The table of the machine file
   is not read: it comes from the travel limits, and it is no real height of the table under the part.
5. **One contact carries.** Whether the upper one tips on it is not judged (#8387).
6. **The user's word is for the gap that was shown:** the setup, the lower fixture and the distance (to 0.0001 mm). It is
   an optional key on the fixture (`gap_word`). An older build ignores it and has no such hold. *Dropped:* a word for
   the fixture as such, because it would cover the next wrong height.
7. **Contact is 0.02 mm**, the value that #8305 uses.
8. **Work is bounded.** One gate run reads at most 40 million face pairs. Past that the post is held as "could not be
   judged", and the user can confirm it. It never passes because the budget ended.
9. **A new gate kind, `fixture_stack`.** *Dropped:* `carried_fixture`, because this clause has no carried stock.

**Cost to change:** one module (`fixture_stack.rs`), one key, one command. When #8305 and this change are both on `main`,
its warning `fixture_stack_not_checked` has no use any more.
