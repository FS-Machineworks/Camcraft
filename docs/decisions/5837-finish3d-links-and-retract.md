## #5837 - Certified Finish3D links, feed-height plunges, and under-plane retract re-reading

**What was decided.**
- Kept standalone `camcraft_motion::finishing3d` generators (`parallel`, `waterline`, `emit_runs`) unchanged, and added `finishing3d::certify_links` in `crates/motion/src/finishing3d/certified_links.rs`, invoked from `crates/app/src/operation/generate.rs` with both the model triangles and `StockCeiling` (`prior_surface` for conservative cylinder clearance on rapid hops and plunges, `prior_ball_surface` for ball-shape clearance on surface-following feed links).
- Internal links between cut spans or waterline rings follow the model and cleared prior stock along a `gaplink::straight_ok`-verified `MoveKind::Feed` polyline when continuous (`dist_xy <= 2 * d`, stock rest `<= max(0.5 * d, 1.5)`), or else hop to the stock-cleared ceiling (`+ 1.0`) when `retract_z` is `None`. Explicit `retract_z` stays at `retract_z` when the model clears it so traverses through standing prior stock still fail `RapidInStock`.
- Vertical plunges from any hop (including initial entry) rapid down to `DEFAULT_PLUNGE_HEIGHT` (2.0 mm) over the higher of model and remaining stock before feeding at `plunge_feed`.
- After the merge of main with #5873 (the prior-grid rapid check pads the tool radius by one cell diagonal), the rapid ceiling `cylinder_at` reads `prior_surface` under the same padded radius (`r + cell * sqrt(2)`). With the bare radius a low hop in `3d/rough-finish` stood inside the pad and verify held the post. Dropped: keep the bare radius and lift each hop by a fixed margin (does not follow the grid cell).
- After the merge of main with #6224 (`clearance_stock::acquit` judges the rapids on the SURE prior grid, `PriorCell::sure`), the link ceiling reads the same sure grid: `LinkCeiling::of` takes the `PriorCell` and calls `sure()`. On the centre grid (`PriorCell::get`) eight Waterline hops in `3d/rough-finish` stood over ridges that only the sure grid shows, and verify held the post (review 6272103185). The hops in the regenerated example rise by up to 2 mm (Z13 to Z15, Z15.106 to Z17); one step-over that fed over the stock is now a hop. Dropped: keep the centre grid and lift each hop by a margin (does not bound the cell, and the verify law would still read another grid); make `acquit` read the centre grid again (undoes #6224's safety fix).
- The test `finish_links_avoid_clearance_and_plunges_rapid_to_feed_height` builds its oracle stock on the same sure grid and the same padded disc, so its bound on a plunge start follows the grid that the generator reads. Unit tests in `finish_links.rs` pin the full-diagonal pad and the sure-grid choice (each goes red under its mutation).
- Extended `clearance_stock::reread_under_plane` to `OpParams::Finish3D { .. }` and added a scoped `finish3d-links-retract-5837` stamp salt in `crates/app/src/operation/stamp.rs`.

**Why.**
- Standalone `finishing3d` has no prior stock grid; lowering hops or plunges unconditionally in `march.rs`/`rings.rs` would crash into unroughed raw stock and break existing unit and golden CL contracts. Passing `StockCeiling` into `finishing3d::certify_links` keeps all geometric certification in `camcraft-motion` while respecting unroughed stock and explicit `retract_z`.
- Scoping the stamp salt to `Finish3D` invalidates saved `Finish3D` caches once without churning `3D Pocket1` or `2d/first-part`.

**Considered and dropped.**
- Changing default `march.rs` and `rings.rs` hop heights globally without prior stock: unsafe over unroughed stock and breaks existing standalone `waterline`/`hop_tests`/`golden_cl` invariants.
- Raising explicit `retract_z` automatically above prior stock: hides user-specified unsafe retract planes such as `retract_z: 15` over a Z16 cap instead of refusing them.

**Cost to change.**
- Low and localized to `crates/motion/src/finishing3d/certified_links.rs`, `crates/sim/src/verify/prior.rs`, `crates/app/src/operation/{clearance_stock,stamp,generate}.rs`.
