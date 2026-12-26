## #9170 - A V-Carve of the stock reads the parts that stand in it

**Decided.** A V-Carve with the stock as its source is refused by name when
an engraved or a stepped part stands in that stock. The rule for the part is
the rule of #9097 (`machining2d::carving_shape`). The refusal names the part.

**Why.** #9097 reads only the solid that is the source. A box stock has no
engraving, so it passed, and the carve covered the whole stock: it cut the
finished land of the part in it.

**Which parts are read.** Each part that the carve can reach:

- a part under Bottom of Part Z is not read. A carve that ends in a layer of
  stock above the part is correct;
- a part beside the stock is not read. The test is the box of the part and
  the box of the stock in XY;
- a part with its top between Bottom and Top is read at its own top, because
  the carve goes into it there;
- fixtures and a model that is only the source of the stock are not parts.

**Where.** In `section_z_of`, which the preview and the generation both call.
Thus the preview draws no outline for an operation that is refused.

**Stamp.** The parts are now inputs of a V-Carve of the stock, so their
shapes and poses are in its stamp. A part that moves, changes or is added
makes the path Stale. The order and the names of the parts do not. No other
kind is changed: their live check at the post stays as it is.

**What is refused now and carved before.** A V-Carve of the stock over a
stepped part with no engraving, when the carve reaches the part. The carve
covers the finished top of that part.

**Limits.**

- The limits of #9097 stay. A flat part with no engraving is still carved.
- An area boundary round the letter does not lift the refusal, as for a
  whole-model source. The picked edges of the engraving do that job.
- A pick on the stock, for example its top face, is a pick and not the stock
  as the source: the parts are not read. What a pick may cut is the question
  of #9123.
- A blank that is a model of its own, picked as the source, is not the stock:
  the parts in it are not read.
- A part with a mesh that has no section (an open one) is refused by name when
  the carve can reach it: with no section there is no verdict.

**Dropped.** The live check at the post in place of the stamp term (the way of
the other stock kinds): it judges the path against a solid part, and here the
question is if the source is a carving shape. A warning in place of the
refusal: the cut is on a finished face.

**Cost to change.** Small: one function, `vcarve_op::stock::check`.
