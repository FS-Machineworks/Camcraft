## #9000 - A feed is read for a shank or a holder in open stock

**Decided:** Verify has a new reach law, (c5) (`sim::verify::wide_reach`). It reads the stock inside the disc of each shank and holder band that is wider than the cutter, at each feed that no other reach law named.

- Law (c) reads such a band only at walls: the region, the stock and the part. A band in the middle of solid stock has no wall under it, so the slot of the issue posted.
- The new law reads rings of points from the kerf to the rim of the band. The finding is the one of law (c): "shank/holder at move N collides with the uncut stock". It holds the post.
- The material at a point is the lower of two readings: what the path itself left, and what the program ahead left. Ground that the program ahead cleared on one side of the holder, and the operation itself on the other side, is air.
- A band wider than the cutter by no more than the tolerance has no ring outside the kerf. The flute reach decides there, as for a plain shank (law (c4)).
- The verify context has a new field, `stock_outline`: the footprint of the stock where the context names no stock region. A Slot off the stock has its own channel for a region, so the stock beside the channel read as air. Only law (c5) reads the field, thus no other verdict changes.

**Why:** The Prime Directive: a holder in solid stock must not pass silently.

**Considered and dropped:**

- More sample points in law (c). Its re-read against the program ahead asks that program alone for the whole disc. A job with ground cleared in part by each program would then be refused.
- Bands wider than the cutter in law (c4). That law asks for the reach of the flutes over the kerf. A wide band meets stock outside the kerf, whatever the flutes reach.
- The stock itself as `VerifyContext::stock` for a Slot off the stock (`judged_stock`). The generator and each other law read that value too. Their results would change, and this issue does not ask for that.

**Limits:** The rings are samples. Stock that enters the disc by less than 0.05 mm between two points of the rim, or a small island between the rings, can be missed at one point of the path. The moves of a canned cycle stay with the cycle law, which reads their depth. A stock with steps, given as a model, is read at its highest point where the path did not cut; the re-read against the solids (#5695) then asks for the whole disc of the holder.

**Stamp:** A saved operation reads Stale one time (`stamp_9000`) when its wide band can go under the top of its stock. An operation with no known bottom or top, and a tilted operation with a wide band, read Stale too. All others keep their stamp. Five shipped examples are rebuilt for their stamps: `multiaxis/indexed`, `2d/edge-work`, `2d/hole-work`, `2d/qa-q01-plate` and `first-4axis-part`. Their NC files do not change.

**Tests of other laws:** Some controls ran a wide shank or holder through the raw block and expected no finding. That is the defect of this issue. Each one now has a program ahead that cut the open ground, or a tool that fits. What the control is about still stands.

**Cost to change later:** One module, one call in the engine and one scoped salt. No stored field, no project format and no parameter changes.
