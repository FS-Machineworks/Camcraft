## #8503 - An open-mesh carried stock does not silently pass a sub-cell jaw

**Decided:** When a carried body has no continuous history, and the column lines and the rectangles between them prove no depth, the post gate names the hold as not judged. It does not report a depth. A depth the columns did prove still stands. A recorded mesh error still keeps the box depth and does not reach this path.

**Why:** `boundary_mesh_penetration_within` returns at once when `continuous_bounds()` is absent. A jaw 0.15 mm inside the part, on a stock mesh that is not closed, meets neither a column sample line nor a four-column rectangle, so the gate was empty. The dexel cell is coarser than that wall (measured pitch 0.375 mm; the columns catch the wall only at about 0.2 mm). Treating the whole cell as material would report a depth on a nest that only touches the part.

**Dropped:** Running the continuous-history scan on `Body::bounds()`. With no history, `classify_region` answers unread and the scan would take the box reach, a false depth on a correct nest. Sampling every point of a material cell has the same false depth: the cell sticks out past the true face.

**Cost to change:** One match in `fixture_carried::fixture_depth`, and the gate line it adds. A later exact read of an open mesh would replace the named gap with a real depth and would delete this file's reason.
