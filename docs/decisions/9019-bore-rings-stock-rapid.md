## #9019 - Rings bore: the first rapid stops above stock over the mouth

Date: 2026-12-25

**Decided:** In the rings bore only, after the cut levels are taken from the mouth, a finite `stock_top` or carried `material_top` that stands over the mouth becomes the first approach plane (`Motion.top_z`), capped at clearance. The first rapid then stops the plunge height above that plane, and the tool feeds down to the mouth. A later level still starts above the cut just made. Stock at or under the mouth does not move the rapid. `descent_from`, `Approach::entry_top`, and the contour bore stay as they are.

**Why:** Rings set the hole's `top_z` to the mouth, and the first descent rapids to `top_z` plus the plunge height. Mouth Z20, stock Z25, and the default 2 mm plunge stop the rapid at Z22, which is 3 mm inside the stock (`Warning::RapidInStock`). The helical bore on the same job already uses `max(mouth, stock_top)` plus the plunge height. A carried material top over the mouth is the same collision, so the rings plane takes that too. The contour entry must not start reading `stock_top` (#4131): an upright approach with `rapid_at_stock_cap: false` keeps its rapid on the top of the cut.

**Considered and dropped:**
- Teaching every contour entry to read `stock_top`. Dropped. #4131 says that plane is the level-law input and must not move an upright rapid.
- Changing `descent_from` for every operation. Dropped. The same #4131 rule: only the rings bore was rapiding through stock that stands over its mouth.
- Cutting a first level at the stock top. Dropped. The levels stay the mouth, then the step-down. The first feed reaches the mouth. The stock only raises the rapid.

**Cost to change later:** `crates/motion/src/machining2d/bore_helix.rs` (`rings_mouth_top`) and the pin `crates/motion/tests/holes/bore_rings_stock.rs`. The height the application stores in `stock_top` is `LevelStock::over_holes` in `crates/app/src/operation/top_stock/level_stock.rs`.

## Correction 2026-12-25

**Decided:** The application sets that `stock_top` from the stock over the hole, the disc the tool sweeps, not from the top of the whole stock box. A program ahead can lower a disc whose stock is analytic. A disc with no readable surface leaves the box top in place.

**Why:** A boss beside the hole, and a face that has already cut the mouth, were feeding from the plunge height above the box. The hole's own stock is what the rapid must clear. The stepped-stock tests still name a rapid that enters a boss this read does not clear.

**Considered and dropped:**
- One bounding box of the whole tool path. Dropped. A boss in a corner of that box, outside every hole, would raise the feed.
- Treating an unreadable disc as air. Dropped. The box top stands at least as high, so the rapid does not enter stock the read missed.

## Reference

- Issue #9019: Ø20 hole, Rings, Ø10 end mill, mouth Z20, stock to Z25. The rapid was observed 3 mm below the stock top. Helical on the same job already stops above the stock.
- The plunge height over the top of the cut is the kernel's existing approach (public RS-274 R-plane practice). No vendor material was consulted.
