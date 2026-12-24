## #8503 - A carried stock with no continuous history does not silently pass a sub-cell jaw

**Decided:** On a carried body with no continuous history, a fixture with no proven depth is named as not judged only when its steel is within one grid cell of a material column in X and Y, and within the slope to the next columns in Z (at most four cells). The gate holds the post and reports no depth. Steel more than one cell clear in X and Y, and more than that slope above or below, posts. A depth that the columns did prove still stands. A recorded mesh error still keeps the box verdict. The rule is one for each shape: a one-piece jaw, two jaws in one mesh, a nest and the built-in vise. The mesh of the fixture gives the distance; the box is only the first test. A fixture whose mesh cannot be read is judged by its box with the same one-cell limit.

**Why:** `boundary_mesh_penetration_within` returns at once when `continuous_bounds()` is absent. A jaw 0.15 mm inside the part then meets neither a column line nor a four-column rectangle (measured pitch 0.375 mm; the columns catch the wall only at about 0.2 mm), so the gate was empty. The material of a column ends less than one cell from its centre. A tilted face also rises or falls between those centres, so the span grows by the slope to the next columns, at most four cells. A step taller than that is not this slope. Thus a wall or a ridge that stands in the part is that near, and steel more than one cell clear in X and Y, and more than that slope in Z, never is.

**Two stocks have no continuous history.** The first is a stock model that is not a closed mesh. The second is each stock that a setup takes over through a tilted turn (`Body::carry_tilted`), a plain box stock included.

**Cost, for the maintainer to see:** Contact is within one cell, and a ridge above or below the column centres is within that slope. So a normal grip, a jaw or a vise that touches the part, is held in the two cases, and so is a plate in that ridge. A flat stock adds no slope, so a vise one millimetre clear still posts. Before this change a grip posted, and so did a jaw 0.15 mm in the part and a plate in the ridge: the gate cannot tell a touch from steel that stands in the part on such a stock. The message names the two causes and the ways out: a stock model with a closed mesh or a box stock, or, also after a tilt, "Its own stock" for the setup.

**Dropped:**

- Naming each unread wall, with no limit on the distance (the first cut of the PR). It held a vise 10 mm clear, and moving the jaws did not help.
- Leaving the tilted turn as it was. It has the same silent pass, and the gate has no reading that is safe there.
- "Model the fixture one cell clear" as a way out in the message. The tool against fixture checks would then read the jaw in the wrong place.
- The box height of the near columns as a depth, or the continuous-history scan on `Body::bounds()`. A cell sticks out past the true face, so each gives a false depth on a correct nest.

**Cost to change:** `open_wall` and `open_neighbour` in `fixture_carried::gate`, and the gate line. An exact read of an open mesh, or a history that is kept through a tilted turn, would replace the named gap with a real depth and delete this file's reason.
