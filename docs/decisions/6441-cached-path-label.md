## #6441 - Cached path label on the heights key; the band sub line wraps

**Decided.** (1) The viewport heights key (the existing height legend)
gets one more line, "Cached path · regenerate", while a shown operation
draws a cache that is not current. "Shown" is the rule that draws the path
(`path_shown`: eye, setup, selected or Show all toolpaths). "Not current"
is a Stale status, or a Failed status that still has a cached path (the old
path stays on screen after a failed run). The line ends when a regeneration
lands and the stamp matches again; a failed run does not end it. (2) The
band's sub line (the stale reason) sat in a scroll area inside
`ui.horizontal`. That row is one line high, so the scroll area showed one
line. It now sits in a frame with a left margin, so the text wraps in the
room below the word row and scrolls only past the existing cap.

**Why.** The issue asks for both. The label is the state word and the
action only; the reason stays in the Issues card (#6176). Keeping the label
inside the existing card adds no new overlay to place.

**Dropped.** A separate overlay for the case with no open operation: the
card is drawn only for an open operation, so a stale path with no open
operation shows no label (the tree badge and the bottom bar still show it).
A cache of the stale flag by `doc_version`: the frame-cost law forbids a
document counter in a key. The walk is the same as the move key's.

**Cost to change.** Low: one function in `path_overlay.rs` and one line in
`heights_key.rs`.
