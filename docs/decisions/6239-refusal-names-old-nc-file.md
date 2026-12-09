## #6239 - A refused post says what is true about the NC file at the target

**Decided.** The status line (app and per-operation post), the MCP `post` error
and the script `cam.post` error get one short clause. With an old file at the
target: "nothing was written; the NC file at <path> is unchanged, from an
earlier post". Without one: "nothing was written to <path>". For a post of one
file per operation: "nothing was written to <dir>; NC files there from an
earlier post are unchanged". The clause is left out when a rollback failed,
because the error then names the files that were not restored.

**Why.** `posting_write::write_all` publishes all files or none and puts every
previous file back on a failure, so "unchanged" is true. The window of the
refusal already said it. A user who read only the status line, the MCP error or
the script error could load the old G-code as the new one. The clause is one
line, as the owner rule for refusal toasts (#6176) asks. The full reason stays
in the Issues card and the refusal window.

**Dropped.** A longer text on the status line (breaks #6176). A check of the
file time (the file is not ours to judge).

**Orphan files of a per-operation post.** A later post with fewer operations
leaves the extra files of the earlier post. No code lists or removes them. The
refusal clause says that files of an earlier post stay. A listing of the extra
files after a successful post is filed as its own issue.

**Cost to change.** One module, `post_refusal_note`.
