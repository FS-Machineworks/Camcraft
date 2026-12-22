## #7223 - Fixture clearance report: exact GJK/BVH signed distance over the collision stack

**Decided.** Added a per-setup fixture clearance report (`camcraft_sim::fixture_mesh::distance`, `camcraft_sim::verify::clearance`, `camcraft_app::fixture_clearance`) that computes the minimum signed distance (mm; positive = clearance, negative = penetration) from cutter, shank, holder, and spindle housing to each fixture's exact collision geometry (closed triangle mesh via GJK/BVH branch-and-bound when available, falling back to exact band-to-box signed distance for unmeshed fixtures such as `Machine/Table`). For drill operations with `Toolpath::cycles`, per-hole minimum clearances are reported alongside the overall minimum, and both the clearance report and `fixture_struck::live_messages` name the same 1-based hole and move index.

A configurable warning threshold (`FixtureClearanceThreshold`, default `0.5 mm` / ~`0.020 in`, configurable per document or per setup and persisted with backward-compatible `serde(default)`) flags positive clearances below threshold as non-blocking warnings (`PostWarningKind::FixtureClearance`). Unchecked or ungenerated operations, unreadable fixtures, unjudged moves, and setups without fixtures are marked `not_checked` and never reported as `pass`.

Surfaces: `Posted.warnings` / `Posted.warning_kinds`, MCP `post` (`fixture_clearance`), `cam.report` (`fixture_clearance`), setup sheet (`FIXTURE CLEARANCE` section), and MCP tools `get_fixture_clearance` and `set_fixture_clearance_threshold` (plus `"hole"` on `get_fixture_findings` hits).

**Why.** Sharing the mill `steel_stack`, arc chord flattening, and `FixtureMesh` / `FixtureBox` geometry with `mesh_steel` keeps mill clearance readings aligned with the collision gate (and avoids the false zero/negative clearances an AABB would produce inside a vise gap or between parallels), while folding `lathe_steel_hits` and `picked_tool_steel_hits` (and marking clear turning ops `not_checked`) ensures operations blocked by the post gate never report `pass`.

**Considered and dropped.**
- *Bounding-box-only clearance.* Rejected by the issue: parallels and vises are single meshes whose AABBs span the entire gap between jaws/bars, which would report 0 or negative clearance for every valid cut through the gap.
- *Blocking the post on below-threshold positive clearance.* Left as a non-blocking warning (`PostWarningKind::FixtureClearance`), while negative clearance (collision) continues to block the post through the existing fixture collision gate.
- *GUI panel rendering.* Deferred to a follow-up UI PR; the data model, setup sheet, post warnings, and MCP tools are complete here.
