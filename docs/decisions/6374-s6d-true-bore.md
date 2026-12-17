## #6374 - The solid law reads a replaced thread against its real bore (slice S6d)

**Decided.**

1. **The thread check gets the radius of the bore beside the thread.** A Thread
   operation on a replaced M8x1.25 declares the basic minor radius, 3.323 mm.
   The bore of the callout is 3.4 mm. The solid law looked for the rim of the
   bore at the declared radius and did not find it, so it refused the thread at
   the mouth. The callout states the bore (`ThreadBore::wall`), and the law
   proves the wall and the mouth on that circle.
2. **No band is wider.** Each vertex of a stated bore must be within 0.01 mm of
   it (0.1 mm or 2 % for a hole with no callout, as before). The cut is held to
   the declared major circle, 4.0 mm. Before, the wall of such a bore allowed the
   cut to 4.077 mm.
3. **The bore comes from the callout, when the job is collected.** It is not
   measured and not stored in the operation. The load of a project proves that
   each callout fits the facets. The toolpath does not read the bore. Pin:
   `the_path_is_the_same_with_and_without_the_stated_bore`.
4. **A typed radius stays honest.** A hole gets the bore only when its radius is
   the basic minor radius of its callout, within 0.000001 mm. Each other radius,
   and each hole with no callout, is read as before. Pin:
   `only_the_thread_of_the_callout_gets_the_bore_of_the_callout`.
5. **What states nothing.** A hole on two different callouts, a bore that is
   narrower than the minor circle, and an external thread.

**Not reached.** A through thread runs one pitch past the exit face. The law has
no proof for that face (#7298), so the post stays held until that fix is on
`main`. A thread that stops at the exit face (break-through 0) posts.

**Dropped.**
- A wider rim limit for each hole. It would also accept a wrong radius that a
  user types.
- A measure of the bore in the facets at the check. It cannot tell the thread of
  a callout from a wrong radius.
- The bore as a field of each hole in the operation. It changes the project file
  and can disagree with the model.

**Cost to change.** One field of the law and one small type of the job.
