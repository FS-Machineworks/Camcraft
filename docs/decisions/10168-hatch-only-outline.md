## #10168 - Auto asks for a contour that stands in a HATCH that no contour draws

**What was decided.**

1. Import still cuts no `HATCH`. It now keeps the layer and the boundary paths of each one
   (`ImportSummary::hatches`): lines, arcs, ellipses and splines, in a block for each `INSERT`,
   in millimetres.
2. A boundary path is drawn when one closed chain has the same course within the join tolerance,
   on any layer. A closed chain that stands in a path that is not drawn, or crosses it, has no
   sure Auto side. A chain beside the path, or round it, keeps its side.
3. 2D Contour, 2D Chamfer, Plasma Profile and Laser Profile ask. A Laser Profile asks for a whole
   profile too. The text names the `HATCH`, its layer and its place.
4. A boundary that cannot be read does not stop the import. It is kept as unread, and each closed
   chain on Auto asks.
5. The project file has the new key `hatches` in a profile, with the conditional version step 118.
   An older CamCraft refuses such a file. It would drop the key and cut the hole on its outside.
6. An operation that read such an Auto side gets one more entry in its stamp, so its saved program
   reads Stale. Each other operation keeps its stamp.

**Why.** The nesting knows closed chains only. A hole whose outline was lost at import is the
outermost chain, so Auto cut it on its outside with no word.

**Choices in the reading of a boundary.** Each one errs to the question.

- Edges that do not join end to end in their file order give their bounding box. A step of at most
  0.1 % of the size of the path is bridged by a line.
- The box round a text in a fill (flag 8) is no outline and is left out. A `HATCH` in paper space
  is counted only.
- A clockwise arc has its angles measured clockwise, as programs that write DXF do.
- One drawing keeps at most 200 000 boundary vertices. Above that it gets one unread boundary.
- A comparison above the work limit makes each chain that has no answer ask.

**Considered and dropped.**

- A question for each drawing with a skipped `HATCH`. Each good plate with a section fill would ask.
- The bounds of a `HATCH` only. An L-shaped fill beside a hole would ask.
- The boundary as a contour that can be cut. A fill is not a contour, and the user did not draw one.
- A refusal of a file whose boundary cannot be read. Such files open today.

**Known limits.**

- A project from before has only the count of its hatches. It asks nothing. Import the drawing
  again to get the question. A question for each such project would also stop good drawings.
- A boundary that is a rough polygon of a drawn circle or spline, more than the join tolerance off,
  counts as not drawn. A chain in it asks.

**Cost to change later.** Small. The rule is in `geometry/src/sketch_hatch.rs`, the text in
`app/src/operation/dxf_hatch.rs`. The key in the project file stays.
