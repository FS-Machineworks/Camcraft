## #5810 - Multi-Axis Deburr treats workholding and machine table as obstacles

- **What was decided**: Multi-Axis Deburr passes workholding fixtures (closed valid meshes when unique, otherwise AABBs as box triangles), `Machine/Table`, and the full holder/spindle stack into `multiaxis_deburr_with_obstacles`. Pose selection checks cut, plunge, exit, and inter-piece rapid sweeps against every obstacle with no chamfer exemption. Unreadable workholding (`unread_steel`) is refused at the operation door.
- **Why**: Previously Multi-Axis Deburr judged poses only against the source part mesh. Fixtures standing beside an edge were struck or caused post-gate refusals without being named or avoided during pose selection. Using obstacle meshes directly without raising the global `air_height` avoids falsely failing unrelated edges when a clamp rises above clearance height, while per-sweep AABB culling keeps checks fast when obstacles such as `Machine/Table` are clear.
- **What was considered and dropped**:
  - Folding obstacle triangles into the part's global `air_height`: dropped because any fixture taller than clearance would abort every edge in the operation, even edges on the far side of the part.
  - Auditing fixtures only after toolpath generation: dropped because candidate poses inside `Max tilt` can tilt clear around narrow clamps when obstacles participate in pose search.
- **Cost to change later**: Low. Obstacle handling lives in `multiaxis_deburr_with_obstacles`, `deburr_clear::blocking_obstacles`, and two small helpers in `crates/app/src/operation/multiaxis_deburr_op.rs`.
