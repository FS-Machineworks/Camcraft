## #5968 - crates/ui/AGENTS.md asks permission only for SolidCraft icon artwork

**Decided:** the SolidCraft line in `crates/ui/AGENTS.md` now says that only
the icon artwork and the SolidCraft name and logo need SolidCraft's written
permission (`LICENSE-BRAND`, clause 3a). The kit, themes, design tokens and
look are used under MIT OR Apache-2.0.

**Why:** the public `LICENSE-BRAND` says that the built-in themes, the UI kit
and the design tokens are not Brand Material. The maintainer decided YES on
issue #681 (6 Dec 2026). The old text said the look or theme needed permission,
which the licence does not say.

**Considered and dropped:** a wider rewrite of the section (not needed: one
sentence was wrong); a change to `assets/ui/LICENSES.md` (it already states the
correct rule). No other file states the old rule.

**Cost to change later:** one sentence in one file.
