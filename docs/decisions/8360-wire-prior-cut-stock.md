## #8360 - wire EDM slug law reads stock left by earlier operations

**What was decided.** `wire_verify::model_sections` guards `setup_stock::carry_refusal_for` with `setup_stock::uses_carried_stock` and resolves the setup stock through `setup_stock::effective_stock_facets` instead of reading only `setup::stock_entity_name`. Before building sections at each plane, `prior_cuts` walks earlier unsuppressed operations in program order (`setup::operation_order`):

- Earlier operations in a setup along a carried-stock chain, and earlier non-wire operations in the same setup, refuse by name so verify never reports a punch as held when earlier material removal is outside the 2.5D wire laws.
- Earlier `WireContour` operations in the same setup without a cached toolpath or readable condition/tab cut-off also refuse by name.
- For each earlier generated `WireContour` operation, `sim::verify::wire::cut_stock` subtracts at every plane within that cut's Z span: its whole-path swept kerf across all passes, and for closed cuts (`Die` / `Punch`) every disconnected piece that stays wholly inside the kerf's convex hull (`plate_at` drops enclosed slugs and loose edge slivers). For `Open` cuts (`Left` / `Right`) that split a plate piece, it keeps only the split sub-piece intersecting the earlier operation's part section when a single piece intersects that part, dropping detached waste offcuts; `Centre` splits and ambiguous `Open` splits refuse by name.

**Why.** Judging a later wire cut against the uncut setup stock misses openings and kerfs cut earlier in the same plate. A tabbed second punch whose tab points at steel already severed by an earlier punch or die reads as held and posts an unrestrained slug. Refusing carried, non-wire, ungenerated, and split-plate predecessors fails closed instead of assuming material remains to hold a tab.

**Limits (not judged).**
- Operations in a setup that uses `StockSource::FromPrevious` are refused through `carry_refusal_for` while wire EDM setup carry is unsupported, and any earlier operation in a carried origin setup refuses by name.
- Thin ligaments that survive between adjacent kerfs (such as the 0.04 mm strip at a 0.7 mm gap) still count as connected plate, matching #8347's limit.
- When no setup stock is defined (`stock: None`), earlier cuts cannot remove plate stock; tabbed punches already fail `TabsDoNotHold` without plate stock outside the kerf.

**Considered and dropped.** (1) Simulating all earlier wire and milling ops in `stock_sim`'s 3D dexel grid and slicing back to 2D: unnecessary complexity and lattice rounding for exact 2.5D wire kerf/slug subtraction, and milling before wire EDM in one setup still fails cleanly with a named refusal. (2) Subtracting only the earlier cut's kerf without its freed slug: a tiny test hole or solid punch interior would stay as fake plate steel inside the earlier cutout.

**Cost to change later.** Two helpers: `cut_stock` in `crates/sim/src/verify/wire/slug.rs` and `prior_cuts` in `crates/app/src/operation/wire_verify.rs`. Pinned by `cut_stock_removes_earlier_wire_cuts_and_refuses_split_open_cuts` (sim) and `a_tab_facing_an_earlier_cuts_opening_refuses_when_kerfs_meet`, `unknown_prior_stock_refuses_by_name`, `named_setup_with_own_stock_verifies_prior_wire_cuts_and_posts`, and `two_open_cutoffs_on_one_bar_verify_and_post` (app).
