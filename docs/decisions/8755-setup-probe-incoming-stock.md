# The probe of a setup touches the stock that the setup stands on (#8755)

**Decision.** `stock_surface_target` reads `setup_stock::effective_stock_aabb`
and `effective_stock_facets`, as the heights and the stamp of the operation do.
It read the own block of the setup. A setup that takes what the one before it
leaves can hold an old copy of that block. When the setup before it cut
nothing, the program ahead shows no carried stock, and the old copy was the
target. The post then corrected the work offset to the old height, with no
message. Where cuts lie ahead, the target is what they leave, as before.

**A cache of an older version** can hold the old height, and its stamp read the
right stock already. So each setup probe on a carried stock reads Stale one
time (`stamp_8755.rs`). Probes of a user and setups with their own stock keep
their stamps.

**A stock that cannot be carried** is refused by the reason of the carry, not
with "no stock".

**Dropped.** To copy the stock of the first setup again when it changes: the
copy can be the user's own statement, and #8078 has its rule for that.

**Cost to change later.** Small: one function and one salt.
