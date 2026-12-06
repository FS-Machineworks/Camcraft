## #5821 - The 2D start-side air room reads the stock's whole silhouette

**What was decided.**

1. **Stacked on #5819.** This branch is built on the head of PR #5819
   (`issue/5681-air-entry-real-stock`) and reuses its
   `operation::air_stock::silhouette` / `missed` and its law (d4)
   (`sim::verify::thin_stock`). Chosen over a copy on `main`: the silhouette
   rule exists once, and the hazard is the same class. Dropped: a second
   silhouette function in `pass_start_stock`. Merge #5819 first; this PR
   then shows only its own files.
2. `pass_start_stock::footprint` - the stock region of the 2D Offset and
   2D Adaptive start-side ladder - is the stock's silhouette (the sliced
   footprint joined with the shadow of its down-facing faces) in the
   operation's frame. `AirRoom::new` grows its plunge point from that
   region's bounds, so the plunge "in air" stands off a flange between two
   slices too. A prism stock gives the same region as before (byte-identical).
3. Where the air room then has no lead from the air to the part that does
   not cross the flange, the level is refused by name (`no air room for an
   Outside entry`), never entered by a silent plunge. The cutter-centre
   area is not widened over the flange: cutting it is no wish of the
   operation. Recommended; dropped: a lead over the flange's edge.
4. Law (d4) reads the 2D Pocket, 2D Offset and 2D Adaptive too (their
   `thin_missed` is the silhouette less the sliced footprint), as a second
   net for any path that still goes down into that stock.
5. **Cache stamp.** The emitted entry moves on unchanged inputs, so a
   scoped salt (`stamp_air_stock`, `air-room-real-stock-5821`) is written
   for those three kinds off Auto on a model stock. A box or bar stock and
   every other kind keep their stamp. Chosen over a bump of
   `GENERATOR_OUTPUT_VERSION` (less churn; the #5789 bump stays free).

**The 2D Pocket.** On a rings start the 2D Pocket passes no stock to its
ladder on `main` (`StartSide::from`), so its Outside Arc entry is already
refused by name ("no air room"). It is not reproduced as a gouge; the
issue's reading of it is a refusal. Pinned in the test.

**Scope left open.** Law (d4) reads axial descents only (a sideways rapid
or an oblique entry into the flange is not read); an inverted stock mesh
fails open there (the pre-review of #5819, items 2 and 4). Both are
#5819's law; this PR does not change it.
