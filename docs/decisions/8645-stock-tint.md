## #8645 - A stock face in the plane of a part face is one even tint

**Decided.** The see-through stock and the fill of the machining region are drawn with
a small depth bias toward the eye. In the plane of a part face they win each pixel.

- **Why a bias:** the two faces have other triangles, so their depths differ by rounding
  and each pixel took the one or the other.
- **Dropped:** to leave out the stock faces that lie on the part (a comparison of two
  meshes at each change, and a stock face can lie on the part for only a piece).

**Cost to change later:** one constant, `ON_MODEL`.

## #8696 - The bias is -4, and it has a reach

**Decided.** `ON_MODEL` is `constant: -4`, `slope_scale: -1.0` (was -16).

- **Why:** the bias is a step of the depth value. In the perspective view the same step is a
  longer distance in mm when the camera is further away, so -16 drew a stock top that lies
  some millimetres below a part face as if it covered the face (a stock 10 mm too low on a
  600 mm part looked right at the top). -4 is the smallest step that still gives one even
  tint in the plane of a face on each size and view of the pin (-2 left patches).
- **Limit.** The reach is still in proportion to the distance. Measured on the software
  adapter (a part of width W, three views, 1,600 points of the top): a stock top that is
  below the part top by more than about 1.7 % of W is drawn as bare part (60 mm: from 1 mm;
  600 mm: from 10 mm; 1800 mm: from 40 mm). A smaller gap is still drawn as covering. The
  pins `a_stock_top_below_the_model_top_leaves_the_top_bare` and
  `a_stock_top_on_the_model_top_is_one_even_tint` hold both ends.
- **Dropped:** a bias that does not grow with the distance (a reverse or logarithmic depth,
  or a larger near plane): it changes every pipeline of the viewport for a drawing aid.

**Cost to change later:** one constant, `ON_MODEL`.
