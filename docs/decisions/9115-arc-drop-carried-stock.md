## #9115 - The axial drop to an Arc entry reads the stock's own top

- **What was decided**: A 2D Contour with an Arc descent refuses by name a tool that is not centre-cutting where the axial drop to the start of the arc goes into stock over Top Z. The guard reads `stock_ceiling` (the higher of the entry's top and the stock's own top, #9038) on the wall side and on the bore side. No move of a centre-cutting tool changes. Its path can get the note about a dive that stands in for the arc.
- **Why**: The application leaves `material_top` empty where the stock is not higher than the plunge height. The guard then read Top Z as the top of the stock. In the application, stock 5 mm over Top Z gave an axial plunge of 3.66 mm into solid, with an empty verification gate, and the job posted.
- **What is refused in addition**: with that stock, a wall-side Arc with a level under Top Z, also without a sweep limit. The arc of the level above ran higher than the plane that the next drop goes to, so a part of the column stands. The same law already refuses a contour of two levels where the stock ends at Top Z. The two now agree.
- **Considered and dropped**:
  1. Give the entry a `material_top` for thin stock in the application - it moves the rapid stop and the start plane of each entry, for each tool.
  2. Let the rapid stop over the stock - the application finds the carried stock by the dive of that rapid (#1559), and the plunge into solid stays.
  3. A ramp or a helix that stands in for the arc - it is a new entry, not a repair of the guard. The refusal names the choices.
- **Cost to change later**: two arguments, and the salt `stamp_9115`, which makes each saved 2D Contour with an Arc descent and such a tool read Stale one time.
