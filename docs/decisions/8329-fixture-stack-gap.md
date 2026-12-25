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
   upper fixture with no flat underside is judged by its box in plan (item 10), and its gap reads the faces that
   point down.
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

Decided 2026-12-24 after the pre-check on the issue (cases A, B1, B2 and C, each now a Rust test) and the pre-read on
the PR (case B3, pinned by two more tests):

10. **Pre-check A: a face that points down under the stock judges who is judged.** A fixture is judged when its
    underside faces lie under the stock's plan, or when a face that points down at or below the stock's bottom lies
    under that plan. The underside still keeps the real contact distance. *Why:* a base with a recessed underside has
    its lowest faces beside the stock box; judged by the underside alone it read "plate only" and its 2 mm gap passed
    silently. *Dropped:* the box of the whole fixture as the judge (the first fix's rule, before the pre-read), which
    also judges a fixture whose box spans the stock with no face of it under the stock; and skipping a fixture whose
    underside polygon misses the stock box.
11. **Pre-check B: every down face is read against every up face under it, and the nearest distance decides.** Each
    pair of a face that points down and a face of the lower one that points up under it gives the gap over the area
    they share: contact within `CONTACT_TOL` carries; a face that only reaches into the lower one (the gap negative,
    its face below the lower one's top) is no contact and makes no gap of its own; otherwise the smallest gap of the
    pairs is the gap. *Why:* reading the lowest face alone answered `Carried` into a plate without a bore and
    `Nothing` in a through bore, hiding the seat's own 2 mm gap (cases B1 and B2); and the first fix's
    first-supported-level rule still let a dowel's distance to a blind bore's floor decide the reading (case B3, the
    pre-read). *Dropped:* reading only the lowest face; and the first-supported-level rule, where the dowel's level
    decides before the seat is read.
12. **Pre-check C: a sliver is no seat.** Every shared-area reading also asks that the narrower side of the overlap
    region's box exceed `MIN_WIDTH` = 0.001 mm. *Why:* a stop reaching 0.00001 mm into a block's side made a sliver
    `Carried` that hid the block's 2 mm gap (case C). The f32 rounding of an STL at plate coordinates reaches a few
    hundredths of a micron, and `MIN_AREA` on a 30 mm side is reached by an overlap of a few hundredths of a
    nanometre; 0.001 mm is about 25 times the worst f32 dust and 20 times below `CONTACT_TOL`. A reach of any width
    into a side reads `Into` (item 11) and makes no hold, so `MIN_WIDTH` stays for the sliver that would otherwise
    read as a seat or a gap. *Dropped:* a larger `MIN_AREA`, because area grows with the square of the width and a
    long thin sliver passes it; and a width relative to the fixture, which has no measured basis.
13. **Pre-read B3: the bore floor is no seat, and a floating tip makes no gap.** The gap a fixture holds is the
    seat's, never the distance a dowel floats over a bore floor. At the wrong height the old reading held the post
    but said 4.000 mm (the dowel to the bore floor) where the plate is 2 mm low; at the right height it false-held
    2.000 mm where the seat touches. The nearest-distance rule (item 11) reads both right: the seat's 2 mm is the
    smallest gap at the wrong height, and the touching seat carries at the right height. Two Rust tests pin both
    rows. *Why:* the message tells the user how much the plate is too low, and there the number was wrong.
    *Dropped:* reading the bore floor as the seat; and a hold for a tip that floats over it.
14. **B-rework follow-up: a fixture that starts higher is neither carried nor gapped under.** A dovetail base has
    undercut flanks; the pallet standing in its groove touches them with the flanks of its tongue. The pair reading
    (item 11) read those flanks as a seat and answered `Carried` in both directions, so neither the base nor the
    pallet ever asked the plate below: a base 2 mm over its plate posted with no message (the proven rows: a
    contour to Z -31 round the part gives an empty verification gate with the plate modelled 2 mm low, and a
    0.1 mm side clearance false-held the base "0.150 mm over fixture 'Pallet'"). The fix, taken from the review
    side's trial fix on the PR: a fixture whose lowest Z starts more than `CONTACT_TOL` above this fixture's
    lowest Z neither carries it nor makes a gap under it — a contact with it chains (`Into`) like a reaching
    face, and the chain still follows a contact. *Why:* a mutual carry must never clear both; a flank that
    touches the side of the fixture above is not a seat, and the fixture above stands on the flank tops, which
    reads unchanged. Every proven row is a test now (the touching flanks, the side clearance, the no-undercut
    control and the cut rows). *Dropped:* carrying on a contact with an undercut flank; and a dovetail-only
    special case — the rule reads each pair, not each shape. A limit of the reading: two fixtures with the same
    lowest Z still carry each other through an undercut.
15. **The fix round's pre-reads: a seat reads across the whole overlap, a sliver's width does not turn with its
    box, and the gap word is no key of the seat.** Three silent passes, each found by a pre-read on the PR, each
    now a rule and a test:
    - A pair carries only when its gap reads within `CONTACT_TOL` across the whole shared area, at every vertex and
      not at its nearest (item 11's contact, read whole): a fin whose sloped face touches the plate at one line is
      no seat. A face that only touches clears nothing and sets no distance of its own (item 16 says what it does;
      the known limit after it says which verdict still turns with the triangulation). *Why:* the old reading let one
      touching line of a sloped face clear the fixture's whole gap, so the post passed silently and the verdict
      turned with the triangulation. *Dropped:* the nearest-vertex carry.
    - The width check of item 12 gains a reading that does not turn: twice the area over the perimeter must also
      exceed `MIN_WIDTH`, and both must pass. The box's narrower side turns with the region, so a sliver crossed
      at 45° read 7 mm wide in its box and was a seat. *Why:* the box alone let the rotated sliver carry the block
      and hide its 2 mm gap. *Dropped:* the box alone as the width check.
    - The seat check's key drops the gap word: `seat_check_seen` hashed the whole fixture definition, so the user's
      word that a gap is right changed the scene's numbers and unconfirmed the hang word of #8305, reviving its
      hold. The key names the sizes and the hangs, and neither is the word. *Why:* two words of the user must not
      cancel each other. *Dropped:* hashing the definition whole.

16. **A contact on a line keeps the lower fixture in the chain.** A pair whose nearest gap is within `CONTACT_TOL` and
    that is no seat reads `Into`, as a reaching face does: no hold for the upper fixture, and the gap under the lower
    one is judged. *Why:* item 15 left a pair with its smallest gap from 0 to 0.02 mm and its largest over 0.02 mm in
    no class. A block that leans 0.06 mm over a riser beside the stock then answered `Nothing`, nobody read the base
    under the riser, and a base modelled 2 mm low posted with an empty gate (proven on the PR, both diagonals of the
    riser's top). *Dropped:* a hold "cannot be judged" for each contact on a line, because it would hold right jobs
    such as a round bar on a plate; and the nearest-vertex carry of before item 15, which hides the fin's gap.
    The test helper `prism` is corrected with it: its sides were half open, and a pin for this row would pass for a
    wrong reason.

**Known limit: a false hold with a distance from the mesh.** A fixture that rests on a line only, with all heights
right, can be held. The pair on the line sets no distance, so the next facet up the slope gives it: a round bar of
20 mm on a plate, a corner line down, reads 0.337 mm with 16 sides, 0.081 mm with 32 sides, and is free with 64. The
verdict and the number then turn with the triangulation, and the number is no height error: do not correct the plate by
it. It is on the safe side, and the user can confirm it. No proven rule tells the bar from the fin of item 15 by its
faces, so this change does not try.

Also read in the pre-check and the pre-read, not changed here: mod jaws and chucks are skipped (item 2 stands);
there is no chuck machine check; a budget-exhausted reading holds the post as "could not be judged" (item 8), and
the `gap: None` wording is left as it is. The pair reading of item 11 reads every up face against every down face,
so a large imported mesh reaches the budget of item 8 sooner; it is then held, never passed.

Deferred from the fix round's pre-reads, each with a reason: the `under_stock` ceiling reading — a recessed or
sloped ceiling above the stock's bottom still passes silently, and its fix needs the caller's semantics and a probe
iteration (a follow-up issue); whether `gaps()` walks every setup or only the program's — a semantics decision with
a wide reach; and the removal of the `fixture_stack_not_checked` warning — it still covers the chuck and mod jaws
that item 2 skips, so it stays until that coverage is verified elsewhere.

**Cost to change:** one module (`fixture_stack.rs`), one key, one command. When #8305 and this change are both on `main`,
its warning `fixture_stack_not_checked` has no use any more.
