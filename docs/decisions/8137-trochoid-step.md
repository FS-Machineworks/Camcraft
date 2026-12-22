## #8137 - A Trochoidal Slot refuses a forward step whose loops leave more than a finishing cusp on the walls

**Decided:** The loops may leave a cusp of at most 5.9 % of the tool diameter on a wall (0.59 mm for a 10 mm tool). The planner reads the cusp on the loops that it laid out, after the engagement limit cut the step. A higher cusp is refused by name, with the largest forward step for this tool and channel. A cusp over 2 % of the tool diameter is named in a note. A saved slot with a step over half the tool radius reads Stale one time.

**Why this number:** It is what a forward step of one tool radius leaves in the narrowest channel. One radius of radial bite is a quarter turn of contact, so it is the widest bite that the default 90 degree limit lets through. A straight slot at the default limit is thus never refused. One finishing contour removes such a cusp in a normal pass.

**Refused, not cut short:** the engagement limit still cuts a step short with a note, as before: a step of 12 mm at 90 degrees generates. A step that the user permits with a raised limit is a wish that the operation cannot meet, and a shorter one makes a longer program. The text gives the value to type.

**Dropped:** Half the tool diameter as a plain limit on the step: on the outer wall of a curve the cusp is higher. The rest on the measuring stock: its cell is about a fifth of the permitted cusp, too coarse for a limit. The gap between the entry bore and the first loop is not part of the limit, because the forward step does not cause it.

**Not touched:** 2D Adaptive lays the same loops with a step of at most one tool radius.
