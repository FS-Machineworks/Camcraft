## #8503 - An open-mesh carried stock does not silently pass a sub-cell jaw

**Decided:** When a carried body has no continuous history, and the column lines and the rectangles between them prove no depth, the post gate names the hold as not judged. It does not report a depth. A depth the columns did prove still stands. A recorded mesh error still keeps the box depth and does not reach this path.

**Why:** `boundary_mesh_penetration_within` returns at once when `continuous_bounds()` is absent. A jaw 0.15 mm inside the part, on a stock mesh that is not closed, meets neither a column sample line nor a four-column rectangle, so the gate was empty. The dexel cell is coarser than that wall (measured pitch 0.375 mm; the columns catch the wall only at about 0.2 mm). Treating the whole cell as material would report a depth on a nest that only touches the part.

**Dropped:** Running the continuous-history scan on `Body::bounds()`. With no history, `classify_region` answers unread and the scan would take the box reach, a false depth on a correct nest. Sampling every point of a material cell has the same false depth: the cell sticks out past the true face.

**Cost to change:** One match in `fixture_carried::fixture_depth`, and the gate line it adds. A later exact read of an open mesh would replace the named gap with a real depth and would delete this file's reason.

**Decided (one-piece jaw):** A box that holds no column centre, on stock with no continuous history, is read again one cell wider in X and Y. Material in that neighbourhood names the hold as not judged. It does not report a depth. A recorded history keeps the clear verdict. A jaw more than one cell clear of the material still posts.

**Why:** The surrounding nest always holds column centres, so its pins never see a jaw whose box stops short of every centre. On this grid (pitch about 0.375 mm) a one-piece jaw 0.05 to 0.2 mm into the part posted with an empty gate. Widening by one cell reaches that wall. A jaw 0.5 mm in already has a column and keeps its depth.

**Dropped:** Reporting the box height of the widened neighbourhood as a depth. The cell sticks out past the true face, the same false depth the first decision dropped. Holding every near jaw as "not judged" is the cost: a jaw that only touches, or that clears the face by less than one cell, is held for a re-check.
