## #8736 - The view stays quick with a large model and with long programs

**Hover: a mesh index for the picks.** Keep the spatial index in the part's local coordinates, keyed by its immutable facet allocation. Each ray uses the live pose. A mesh replacement gets a new index even if the facet count is unchanged.

A pointer move can ask for a front face and several lines of sight to candidate edges. The index removes distant triangles from those searches. The existing ray test still decides each hit, with the original facet order breaking distance ties. Caching a screen position would save work only when the pointer stayed still.

The cost is one index build per new mesh and storage for the bounds and facet indices. Changing the index later requires matching the linear pick and preserving visibility at edges and corners.

**Paths: one list of the visible operations.** The overlay and the viewport key need the same paths in the same order. Keep the ordered entity IDs until the history, observed display inputs, selected entities or browser eyes change. The display revision includes direct writes to the active setup and operation order. The selection value also covers picks made outside the window's selection helper.

Rebuilding the list per reader cloned each operation to check its setup. A document counter alone would miss a view change. This choice retains the current visibility settings and a list of IDs, and can rebuild on unrelated history changes. Filtering the list further would require narrower change tracking. The program and its checks keep their own operation order.

**Both bounds of a turned part.** The grid needs the bounds in the active setup while the triad needs the bounds in document coordinates. A single pose per mesh made the two readers evict each other's bounds every frame. Keep the two most recent poses per live mesh, using the existing weak facet reference, length and pose bits.

Computing one union for the two views would move the grid or change the length of the triad. Keeping every pose would grow with each move. The second entry costs one extra pose and its bounds per live mesh, and a third pose needs a new walk. These bounds are for display only.

**A face table is checked once.** Reading a body for a pick or a wire overlay used to check every source face, edge and run even after a successful landing. Keep the validation result under the table allocation and the current facet count. The reader still checks that the current model revision and facet count match the landed record. The weak reference allows a replaced table to go away.

Trusting a matching revision alone would let a malformed replacement through. A digest would still visit every face on a warm read. The small bounded cache can repeat validation after eviction. A different table representation would need an equally reliable way to detect a change before reusing a result.

**While the index is made.** A mesh of 4,096 triangles or more gets its index and its edges on a worker. The hover waits for them; a click does not. Making them in the frame at the first hover stopped the window for 9 s with 720,000 triangles. After half a second the hint line says so, and the words go by themselves. An edge click in that time makes the edges in the frame, as before, and the words say that it can take a while. Holding that click until the edges are ready was dropped: the camera, the armed tool or the document can change before it lands, and a late pick would then be another pick than the user made.
