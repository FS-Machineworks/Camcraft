## #5769 - Recheck first XY traverse clearance against live workholding at post time

**What was decided:** Leave `GenStamp` free of workholding so moving, adding, or removing tagged fixtures keeps `OpStatus::Ok`. Add `first_traverse_live::{effective_warnings, entity_warnings}` to recompute live first-traverse verdicts across upright, 3+2 tilted, rotary swept, posed, and carried-stock (`#319`) laws, preserving cached verdicts when live evaluation cannot complete cleanly. Call it from the post stream (`posting::op_streams_through`, see the next entry for which post each path reads), `posting_sim::kept_moved`, `script::api::{holds_post, op_view}`, `mcp::job::{op_full, verify}`, and `ui::egui_app::post_refusal::summary::from_reason`.

**Why:** Keeping live first-traverse rechecking in the post warning stream, verification views, and refusal summary (rather than `GenStamp` or `verification_gate`) preserves `OpStatus::Ok` on fixture edits, blocks posting and `verify` whenever a live fixture exceeds the first-traverse plane even off the swept path, unblocks posting when a fixture moves clear in Z without regenerating, exposes any masked stock-top or carried-stock violation, keeps `kept_moved` active when a cached fixture warning clears, and leaves `verification_gate`'s swept-toolpath contract intact. Per-frame UI readers (`OperationState::of` and `op_page::status_text`) stay on cached `tp.warnings` in this PR to avoid per-frame model/stock facet cloning and are tracked in follow-up issue #5886.

**What was considered and dropped:** Including fixture hashes in `GenStamp` (forces regeneration on workholding edits), mutating cached `toolpath.warnings` inside fixture commands (drops generation diagnostics if the fixture moves back), calling `live_warnings` on every egui frame without revision-keyed caching (clones source and stock meshes per frame), and injecting first-traverse warnings into `verification_gate` (breaks tests that assert swept-only `verification_gate` results).

**Cost to change later:** Low; contained to `crates/app/src/operation/first_traverse_live.rs`, `posting.rs`, `posting_sim.rs`, `script/api.rs`, `mcp/job.rs`, and `crates/ui/src/egui_app/post_refusal/summary.rs`.

## #5769 - The live recheck reads the rotary order of the script that writes the program

**What was decided:** The post stream takes the text of the script that writes the program (`posting::op_streams_through`), and `first_traverse_live::post_warnings` reads that script's own `rotariesBeforeTraverse` declaration (`first_traverse_posed::post_order_through`). The single-file gate (`posting_preview::gate`), the per-mount post with an explicit script (`posting_mounts::post_each`) and the per-operation post (`posting_per_op`) pass their script. A path with no script of its own (the native Agie job, `posting::op_streams`, the verification views, MCP `verify`, the script API and the UI refusal summary) reads the setup's mounted post, as before.

**Why:** The first version read the mounted post on every path. A Fanuc script given at post time under a Tormach PathPilot mount (which turns the rotaries first) then wrote a program that the Fanuc mount refuses. The NC is written by the given script, so its order is the one that the first traverse runs in.

**What was considered and dropped:** Taking the stricter of the two orders (mounted and given). It refuses a script that truly turns the rotaries first, for a reason that is not true of the program written. Known limit: a user's own script given at post time that declares `rotariesBeforeTraverse` is taken at its word, as a mounted one is, but there is no path note at post time (the note of a mounted user script is written at generation).

**Cost to change later:** Low; one parameter from the three post entry points to `live_warnings`.

## #5769 - A table refusal stands when the live read cannot judge the table

**What was decided:** When the live read returns the note "the machine table is not judged" (the mounted head-tilt machine does not state all of the X, Y and Z travel), the cached verdicts that can come from the table stand: `FirstTraverseUnderTable`, and `FirstTraverseLow` with a steel top (the table's face counts as steel). The post line of such a verdict says that it is kept from the last generation and gives the note. The stock verdicts are still replaced by the live read.

**Why:** The first version dropped each cached first-traverse verdict when the live read completed, and discarded the note. A machine swap to one that states no travel then cleared a table refusal and the post wrote NC with no disclosure. A read that cannot judge the table proves nothing about it.

**What was considered and dropped:** Keeping only `FirstTraverseUnderTable` (the table's face as the higher top is a `FirstTraverseLow` of steel and would still clear). Returning `None` from the live read (keeps every cached verdict, so a clamp moved clear on such a machine would never unblock, and a new live fixture verdict would be lost). Known limit: a cached steel verdict of a clamp that was since moved clear also stands on such a machine; it is the stricter reading, the line names the reason, and a regeneration judges it again.

**Cost to change later:** Low; contained to `first_traverse_live::merged`.

## #5769 - Deferred: the Klartext `M140 MB MAX` entry is not read as a safe first traverse

**What was decided:** Not implemented in this PR. The review's should-fix asked the live recheck to accept the Klartext entry that retracts with `M140 MB MAX` before the first traverse.

**Why:** It loosens a safety refusal, and it needs a new declaration of the post script (as `rotariesBeforeTraverse` is one) with a posting test of the real order for each shipped post that declares it. That is its own change with its own review, not a review fix.

**What was considered and dropped:** Reading the post name or the script text for `M140` (a guess about the written order, not a declaration).

**Cost to change later:** Medium; a new post declaration, its reader in `post::dialect`, and the tests of each declaring post.
