## #6374 - A modeled thread becomes a tap-drill bore (slice S6a)

**Decided.** `EditThreadCallouts` replaces modeled threads of a STEP model with
bores at the tap-drill size, and puts them back. Each call is all or nothing
and one undo step. No tool and no button reaches the command in this slice.

1. **One rule gives the geometry.** The facets are
   `plug(original, all callouts)`. The original is the model before its first
   replacement: the facets, the solids, the B-rep face table and the thread
   record. A replace and a restore both start from it. With no callout left the
   facets are the original, bit for bit. Pins:
   `a_restore_builds_from_the_original_whatever_the_order`,
   `each_solid_of_a_model_keeps_its_own_facets`.
2. **Only a certain thread is replaced.** The state must be `ready`. A thread
   that is partial, blind, cut by another feature, left-hand, or of no certain
   size is refused by name, and the other threads of the call stay too. The
   plug then checks its result (closed, radius, volume, locality), so a find
   that does not fit its facets is also refused. Pins: the three
   `..._refused...` tests.
3. **The record holds the widths of the root flat and the crest flat.** The plug
   needs them for its volume check. A record of an earlier build has none: the
   refusal says "run detect_threads".
4. **The B-rep face table is dropped while a bore stands.** Its faces describe
   the modeled thread. The hole centres then come from the mesh, as for a model
   with no table. A restore brings the table back.
5. **The project file keeps the original, at version 103.** An older build would
   keep the bore and lose the thread without a word, so it must refuse the file.
   A callout that does not read refuses the file. The file holds the facets of
   the model two times while a thread is replaced.
6. **A callout that does not match the facets holds the post.** The load builds
   the geometry again and compares it within 1e-6 mm. If it differs, the load
   says so, the callout is not used, and the post is held by name. The way out
   is to restore all threads (this gives the original model) or to import the
   file again. Pin:
   `callouts_that_do_not_match_the_facets_hold_the_post_until_a_restore`.
7. **What other commands do.** A repair and a new scan are refused while a
   thread is replaced. An update from a file drops the callouts and says how
   many. A copy, a delete and its undo carry them. A stock made from the model
   gets the bore. A raw-stock-only mark is dropped, as in each change of the
   model's geometry; undo brings it back.

**Why.** Two threads can share an end face, so a bore that is cut into facets
that hold a bore already could not be taken out again. One original and one pure
function have no such case.

**Dropped.**
- A command that removes callouts and keeps the bore. The restore of all threads
  is a way out that loses nothing.
- File keys for "set by user" and "forced". No command of this slice can set
  them. The slice that adds one takes its own version step.
- The original as an index map over the new facets. It is smaller, but a fault in
  it would lose the model.

**Cost to change.** The file key needs a version step. The rest is two small
files and the record component.
