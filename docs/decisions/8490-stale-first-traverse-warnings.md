## #8490 - The first-traverse warnings follow the mounted post file's content

**What was decided.** The cache key of the operation page's first-traverse
warnings and the key of the post hold carry the SHA-256 digest of the text
of the mounted post script, not the file's modified time. A mounted file
post whose script does not read carries a fixed marker digest, so its key
moves when the file goes away or breaks. A builtin post carries `None`: its
text is interned once per process.

**Why.** An edit of the post file outside the app moves no observed ECS
component: the path signature and the first-traverse revision stay, and the
edit can keep the file's modified time. The cached warnings and the hold key
then stay on the old post, and the page shows warnings the new script would
not give, or misses new ones. The trust that a shipped post starts at the
top of the axis reads the script text against a compile-time digest, so the
text is the input that decides; the key follows the input.

**Considered and dropped.**

- The modified time (the old hold key): the reported repro keeps the time;
  a same-length comment edit is invisible to it.
- Modified time and size together: the same repro defeats size when the edit
  replaces characters one to one.
- A stat fast path before the digest read: it would skip the digest exactly
  when time and size are unchanged, which is the reported repro.

**Cost to change later.** The digest reads the small post file once per call
of the cached warning read (one read per UI frame per operation). If that
ever shows in a profile, a content hash cached by (len, mtime) with the
digest as the miss path would need care: it must still move on a
time-preserving edit, which is the whole point of this change.