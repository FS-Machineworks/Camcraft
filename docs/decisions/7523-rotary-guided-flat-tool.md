## #7523 slice 3 - Rotary Guided takes a flat end mill (and, since #8210, a bull nose)

**Decided (recommended option taken unattended).**

1. This slice opens **Rotary Guided** to a flat end mill only
   (`tool_law::ROTARY_GUIDED`); the bull nose was refused (7 below) and
   is taken again since #8210.
   It is stacked on slice 1 (#8010, Rotary Parallel: the contact model
   and the seat) and on #8018 (the Rotary Guided and Flow leads read the
   whole tool column), and merges after both. Rotary Flow is slice 2, a
   separate pull request; Rotary Contour and Offset and the five-axis
   kinds keep their ball door.

2. **What the generator assumes, and the contact model.** The Rotary
   Guided kernel plans BALL CENTRES: the guides' twist, a pass family
   spaced on the pushed-out ball centres, the swept-ball proof
   (`rotary_guided`). With a flat end mill or a bull nose the kernel is
   run unchanged with a ball of the cutter's own diameter and the real
   flute, shank and holder (`rotary_guided_shaped::ball_of`), and every
   point it states is then seated for the real cutter by slice 1's seat
   (`rotary_parallel_shaped::Seat`, unchanged): the point stays on the
   radial through its ball centre with the same pose and moves out along
   that radial until the face, the rim or the corner rests on the mesh
   (`rotary_shaped_drop`). The seat's proof depth is slice 1's
   (`proof_depth`, made `pub(super)` for this module; its value is
   unchanged). Every move between seated points is proved
   never to carry the real cutter (and a shank wider than it) deeper
   than the seat's depth into the part, with its pose turning on the
   great circle (see 6 for a controller that lerps the letters), split
   where it is not, cut as a step where the seat jumps, or refused by
   name; every rapid is proved clear. Slice 1's decision file has the geometry, the proofs and the
   depth (0.002 mm, or the chord budget if smaller; less for a bull nose
   at a small tolerance). The chord budget is a quarter of the
   operation's tolerance (the kind has no chord tolerance of its own).
   - The seat takes a non-round section: its drop reads the facets, not
     a meridian, and the ball kernel's passes are one law on every
     section (slice 1 refused non-round parts only because Rotary
     Parallel plans them with a different pass law, the wrap passes).
     The oval, flatted and keyed bars are pinned with a gouge checker.
   - Ball-nose behaviour is unchanged: the ball takes the old code path;
     the seat runs only for a flat or bull-nose tool.

3. **One long chord across a flat.** The seat proves each move in
   pieces of at most half the cutter radius. Where those pieces lie on
   one line at one pose (a pass across a flat, the A axis held), they
   are joined back into one chord (`rotary_guided_shaped::joined`): each
   piece was proved, and together they sweep the same cutter over the
   same line, so the joined chord needs no new proof. The meeting point
   may stand at most 1e-9 mm off the joined chord. This keeps the
   maintainer's preference of one long chord across a flat (#7169's
   Route A). Turns, bends, rapids and feed changes are never joined.

4. **Verify reads the real cutter.** Rotary Guided is a `Mode::Rotary`
   kind: slice 1 already routes a flat or bull-nose cutter under that
   mode to the posed sweep of #7520 (law (f)), so a rim or a corner
   inside the part is a `Gouge`, and the rest is `RestUnjudged`, which
   holds the post by name. Nothing in the verifier changes here; the
   app tests pin that the Guided program is swept on the real cutter at
   a tolerance of 0.01 mm, and the mutation "the ball program used for
   a flat tool" turns them red with a `Gouge`.

5. **Refused by name for a flat or bull-nose tool** (motion
   `rotary_guided_shaped::refuse`, pinned in
   `rotary_guided_shaped_tests.rs` and through the app in
   `rotary_guided_flat_tool.rs`):
   - a lateral shift (the seat stands the cutter on the radial through
     each ball centre; a shifted pose is off it);
   - a stock to leave (the kernel plans a ball grown by it);
   - a stepdown or a max passes (the levels are laid and proved for a
     ball);
   - the tangential pass lead (its arc keeps the pass's pose while the
     tip moves along the pass, so on a twisting pass its points stand
     off the radial the seat needs; #8018's column read reads the ball
     stand-in there, not the flat's corner below the ball centre);
   - "Do not touch" items (their keep-out is built around a ball);
   - stock that goes on past an end of the model, unless the axial
     window stops at least the cutter's reach (its diameter and the
     tolerance) short of that end. The seat reads the part only, never
     the held stock past it, and the cutter reaches that far past the
     last pass. (The ball kernel's own passes cut into that held stock at
     the end's plane too; that is the ball as before and not changed
     here.) A window that stops less than the reach short, even 0.001 mm,
     is refused;
   - the kernel's link styles and bands, which the operation does not
     offer.
   Lead and lag stay refused for every tool on this kind, as before.
   The guide end-rim refusal (a guide that is an end loop or rim) is
   unchanged. The app reads the kind's settings by their project-file
   names (`tool_law_guided.rs`) and refuses by name every one that the
   list there does not know, so a setting added later is never dropped
   without a word for a flat tool.

6. **The controller's pose between two points.** The seat proves a
   turning move with its pose on the great circle between its ends; the
   controller (and the verifier, #7520) turns it by lerping the canonical
   A and B letters. The two agree to a hair except where B flips half a
   turn (the axis crossing the A pole, an axis along -Y or +Y): a Guided
   pass that twists through it (the twisted hexagonal bar) has its
   letters swing the axis up to the pole distance off the proved pose,
   and the verifier read a rim cut there. A cut whose letters stray from
   its great circle by more than an eighth of the tolerance over the
   cutter's reach (the radius with the flute) is split at points of its
   own proved motion (the tip on its line, the pose on its great circle)
   until they do not (`held_to_letters`, at most 20 halvings, else
   refused by name). Pieces of a proved move need no new proof. A run on
   one B is the great circle already and stays whole, so the long chord
   across a flat is untouched. What is proved is the motion on the great
   circle, which is the real motion of an X-only rotary (every app test
   runs one). A controller that lerps A and B may carry the cutter up to
   that eighth of the tolerance off it by design; the pre-review's
   checker read no extra depth from it on 78 programs. The stray is read
   at 16 samples, not bounded: a denser read found it up to 0.3% over the
   room between samples. Rotary Flow's slice (#8119) cuts at the pole
   exactly instead, which is tighter; unifying the two is a follow-up.

7. **The bull nose (refused by this slice, taken again by #8210).**
   The kernel seats and proves it like the flat (the gouge checker pins
   it on every part above). This slice refused it by the tool door and
   by name in the generator, because the verifier could not read it on a
   pass whose pose turns: its posed sweep (#7520, `posed_gouge`) read a
   cut ACROSS the cutter and took the swing of its pose steps off the
   allowance as a plain length. On the twisted hexagonal bar at a
   tolerance of 0.01 mm that read 0.0071 mm against the 0.0050 mm the
   swing left, while the true depth along the surface normal was about
   0.0002 mm (#8168).
   - **#8210 lifts the refusal.** #8190 now reads a leaning interval on
     the cutter's core at the true depth (`verify::posed_erode`), so the
     swing no longer reads as more depth than it makes. The tool door
     offers the bull nose again (`tool_law::ROTARY_GUIDED`), and
     `guided_cutter` seats it like the flat. Pinned in the app
     (`rotary_guided_flat_tool/bull_nose.rs`): the #8168 program
     (BB-0600-R1 on the twisted hexagonal bar along its helical crease,
     tolerance 0.01 mm) is judged on the real cutter with no `Gouge` and
     no `EnvelopeUnjudged`, and the rest holds the post by name, as for
     the flat. More than 100 of its feeds turn. With #8190's core
     reading turned off, the same test reads `Gouge` again.
   - **A real gouge is still a `Gouge`.** The same program, read against
     the bar with its flats raised by 1.5 x the allowance, reads a
     `Gouge` at a feed whose pose turns.
   - **Still refused by name: a bull nose whose flute ends inside its
     corner** (flute length under the corner radius). Its flute top is a
     sharp rim on the sloped corner. #8190 keeps the old radial reading
     for such a stack, so a proved turning pass can still read the false
     `Gouge` of #8168. A flute that ends exactly at the corner's top is
     read on the core and is taken.
   - Unchanged: a move the verifier cannot bound is `EnvelopeUnjudged` by
     name, never a pass. The rim gap of a held leaning flat end (#8197)
     is a separate limit: it touches a bull nose only when its corner is
     smaller than the dip (#8197's table: corner 0.2 and 1.0 read
     exactly at 1.000 x tol; a corner of 0.02 reads clean up to 1.25 x tol
     on a held lean, the flat end mill, already on main, up to 1.41 x),
     and the flat end mill on this kind is not changed by #8210.

8. **The seat's words.** The seat names Rotary Parallel in its own
   refusals (a constant of slice 1's module). This slice does not change
   the shared seat: a refusal of the seat that starts with that name is
   given this kind's name (`in_this_kind`). A kind parameter on the seat
   is a change to the shared contact model, left to its owner (the
   Rotary Flow slice needs the same).

**Dropped.**

- Seating the tangential lead: needs the seat to take a held pose that
  is off the radial, a change to the shared contact model.
- Planning new passes for the flat tool (constant-azimuth passes): a
  larger change; the ball's passes with a seated contact are proved
  here.
- Measuring the rest, so a flat program can post: the next slice of the
  rotary half for every kind.
- Opening the bull nose: done by #8210 after #8190 (7 above). A bull
  whose flute ends inside its corner stays refused; opening it needs the
  verifier to read that rim on a turning pass without the radial
  over-read.

**Cost to change later.** Small: `rotary_guided_shaped` is one entry
point over the unchanged ball kernel and the unchanged seat. Lifting a
refusal means proving that option's moves through the seat.
