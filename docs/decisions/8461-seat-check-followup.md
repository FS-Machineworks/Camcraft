# The seat check after its first merge (follow-up of #8305)

1. **A vise that holds nothing is spare only beside another holder.** When it is the only workholding of the setup, it is
   held, and "Seat on the stock" puts it under the part. Any other fixture that touches the stock counts as a holder, a
   clamp on the table too. A setup with no workholding at all is not held, as before. *Dropped:* a warning only, because
   decision 8 of #8305 holds a post when nothing is shown to carry the part. The text names the ways out: seat it, delete
   it, or model what holds the part, also when the vise cannot be closed on the stock.
2. **A part hangs only in jaws.** "Part hangs here" needs a vise, a chuck or a mod vise that has the part. Over a plate or
   a block with no jaws in the setup, the answer is "Held by something else": something that is not in the model holds the
   part. The post then writes with a warning each time. An answer that was given before for such a plate asks again.
3. **A convex body is judged by its own planes.** Four corners in plan do not make a block: a wedge read as one was held
   where it stood clear. Up to 64 planes are cut exactly; a body with more, or with a hollow, goes to the scan.
4. **The kept answer goes with its document.** A new and an opened document drop it, so the meshes of the closed one are
   let go.
5. **A film gives the stock no size.** A contour that ends exactly on the bottom of the stock leaves columns of no height
   round the part. The seat rules did not count them, but the box of the incoming stock (page, setup sheet, MCP) did.
   Both use one number now: 0.02 mm. It is over the rounding of a carried height and under each floor that a program
   leaves on purpose. *Dropped:* 0.05 mm, because the seat rules would then pass a gap that they hold now. A tool, a
   holder and a rapid are judged against each column as before.
6. **Jaws on a thin floor are named.** When the jaws hold less than 1 mm of steel and the part stands more than 0.5 mm
   behind it, the seat check warns with both numbers. It is a warning and no hold, because the seat rules ask no least
   grip height of any vise. **Limit:** built-in vises only; a chuck and a mod vise do not say it.
7. **A small step in the jaws is a full grip.** 5-axis jaws press their teeth into straight sides over a few mm. A jaw that
   is itself low asks for half of its own height, not for 1 mm. The steel there must also be 1 mm high or more in all,
   with what stands above the jaw: a side goes on above it, and a floor ends in it. A jaw with a dovetail lip has sloped
   flanks behind its edge: the seat check gives the numbers of the edge, says that it does not judge flanks, and "I checked
   the seat" answers it. **Limit:** a dovetail cutter
   takes nothing off the stock that the next setup takes over, so the foot stays straight there.
