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

Decided 2026-12-24 after the pre-check on the issue (cases A, B1, B2 and C, each now a Rust test):

10. **Pre-check A: the whole fixture judges who is judged.** A fixture is judged when the plan of its whole solid lies
    under the stock box, not only the plan of its underside faces. The underside still keeps the real contact distance.
    *Why:* a base with a recessed underside has its lowest faces beside the stock box; judged by the underside alone it
    read "plate only" and its 2 mm gap passed silently. *Dropped:* judging by the underside footprint alone (case A),
    and skipping a fixture whose underside polygon misses the stock box.
11. **Pre-check B: the seat is read level by level, from the lowest up.** The down-pointing faces are grouped into
    levels (their lowest corner within `CONTACT_TOL` of the level) and read from the lowest level up; the first level
    that has a face up under it decides `Carried` or `Gap`, and a level with nothing under it is passed over. The old
    whole-underside reading stays as the fall-through when no level decides, or when the fixture has no down faces at
    all (a tilted bar is read by its box in plan, as item 3 says). *Why:* a dowel 5 mm under the seat answered
    `Carried` into a plate without a bore and `Nothing` in a through bore, hiding the seat's own 2 mm gap (cases B1
    and B2). *Dropped:* reading only the lowest face, where the dowel decides everything; and requiring every level
    to be supported, which refuses a seat that overhangs.
12. **Pre-check C: a sliver is no seat.** Every shared-area reading now also asks that the narrower side of the
    overlap region's box exceed `MIN_WIDTH` = 0.001 mm. *Why:* a stop reaching 0.00001 mm into a block's side made a
    sliver `Carried` that hid the block's 2 mm gap (case C). The f32 rounding of an STL at plate coordinates reaches a
    few hundredths of a micron, and `MIN_AREA` on a 30 mm side is reached by an overlap of a few hundredths of a
    nanometre; 0.001 mm is about 25 times the worst f32 dust and 20 times below `CONTACT_TOL`. *Dropped:* a larger
    `MIN_AREA`, because area grows with the square of the width and a long thin sliver passes it; and a width relative
    to the fixture, which has no measured basis.

Also read in the pre-check, not changed here: mod jaws and chucks are skipped (item 2 stands); there is no chuck
machine check; a budget-exhausted reading holds the post as "could not be judged" (item 8), and the `gap: None`
wording is left as it is.

**Cost to change:** one module (`fixture_stack.rs`), one key, one command. When #8305 and this change are both on `main`,
its warning `fixture_stack_not_checked` has no use any more.
