# #6374, replace slices a to d as one PR (state of 18 Dec)

Decisions taken while the four shelf slices were brought up to `main`.

1. **One PR for the four slices.** The code change is about 1600 lines
   (tests, data, docs and decision files apart). Chosen: one PR, because the
   slices are stacked and each one needs the one before it (callout record,
   operations, MCP, true bore); a split would need three branches that all
   gate on the same fixture. Dropped: a split after slice c.
2. **The #7462 fix is main's.** Slice a carried the same fix as #7514. The
   copy is dropped; `model.rs` and `model/geometry.rs` equal `main`.
3. **The solid-law grant is main's.** #7488 (the same grant, "on a cutting arc
   only") is on `main`. `solid.rs` and `solid_index.rs` equal `main`; slice d
   keeps only the stated bore (`ThreadBore::wall`). Dropped: slice d's copy of
   the grant and its stamp word.
4. **The mouth proof is #7306.** It is open. The test
   `the_thread_mills_of_both_replaced_holes_post` stays ignored. Its marker
   no longer starts with `known-fail #`: a test root with that text needs its
   own test target (`roots_tests`), and the marker names an open PR, not a
   known fault of `main`. Remove the ignore when #7306 is on `main`.
5. **Reason after a repair: "import the file again".** `detect_threads`
   refuses on repaired facets, so the older words "run detect_threads, and if
   it refuses, import the file again" sent the user to a step that cannot work.
   Pinned by `after_repair_model_the_step_named_is_the_import_and_it_works`.
6. **Tool text.** `generate` and `verify` say "an axial hole": the notes match
   axial holes only.
7. **Boundary ratchet.** The new modules named `flecs_ecs` four times
   (`flecs_ecs_lines` 105 -> 108 with the lines of #7238 on `main`'s count).
   The three later modules of the feature take `Entity` and `World` from
   `thread_callouts`, which names the crate once. The count is 105, as the
   baseline. Dropped: raising `xtask/boundary-baseline.txt` (a process file).
8. **The project step is v104.** `main` took v103 for the maximum chip load of
   a tool (#6137) while this branch waited. The step of the replaced threads
   stands above it. A file with both keys is v104, and this build reads both.
   Pinned by `the_project_file_keeps_the_bore_and_the_way_back` and
   `a_file_with_both_steps_takes_the_higher_one_and_reads_both_keys`.
