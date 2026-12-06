## #5625 - Batch the verify sample grid by cut plane

**Decided unattended by the worker**, for the maintainer to confirm at the
merge:

- **One grid per cut plane.** Law (c) still samples the region, the stock,
  and every distinct cut plane's own nudged boundary. It builds a
  `SampleGrid` for the region and the stock, then one grid per plane, and
  drops each grid before the next. The verdict is the max over those
  samples (part outranks stock outranks clean). Law (c3) reads the same
  batches. It drops a stock-only sweep on a move law (c) already convicted,
  and it skips a move only after law (c) has named the part.
- **Why.** One grid reserved its map for every plane's samples at once. A
  3D finish after drilling grew that reserve without a bound (about 20 GB).
  The law does not read a sample's plane, and a repeated sample cannot move
  a max, so splitting the list cannot hide a hit or add one.
- **Once per path.** A move's reach points, its band discs and its sweep
  turn cells do not depend on the plane. The discs are indexed once, in
  the same cells one sample grid would read, and each plane's samples ask
  that index and are then dropped. Querying a fresh sample grid from every
  plane would repeat the moves-times-planes search #3588 removed. The
  verdict is still the max over samples.
- **Dropped.** One section per slab. That reverses #3831: a shared section
  does not keep the nudged vertices. A band-width threshold or spaced wall
  samples. #3831 says neither proves coverage. Dedup of the full list
  before the reserve. The samples are almost all distinct, so the reserve
  stays the full set.
- **Cost to change later.** A wider batch, or one grid again, must keep
  every plane's own samples and the same warnings. The pin is
  `each_sample_grid_holds_one_plane_of_a_many_plane_ramp`.
