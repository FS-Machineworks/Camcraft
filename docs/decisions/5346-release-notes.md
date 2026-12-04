## #5346 - `cargo xtask release-notes` writes RELEASE_NOTES.md, CHANGELOG.md rows, and known issues

**Decided.** Added `cargo xtask release-notes --version X.Y.Z [--from <ref>] [--to <ref>] [--repo <owner/repo>] [--cut-list <N,M>] [--date <YYYY-MM-DD>] [--cut-line <text>] [--dry-run]` in `xtask/src/release_notes.rs` and `xtask/src/release_notes_fmt.rs`.

- Merged PRs are collected from `git log --first-parent --merges <from>..<to>` (`Merge pull request #<N> ...`, defaulting `--from` to the newest `v*.*.0` tag before `v<version>`).
- PR metadata is read through `gh pr list --state merged --limit 500`, with per-PR `gh pr view <N>` fallback if a merged PR in the range is older than the 500 most recent PRs. A missing `gh` binary returns a clean error without panicking.
- Each `CHANGELOG.md` row uses the PR body's `Changelog:` line (skipping the row when `Changelog: none`), or falls back to the merge commit's subject when no `Changelog:` line is present. Any existing `Unreleased` rows in `CHANGELOG.md` are promoted to `<version>`.
- Open `P1` and `P2` issues are read via `gh issue list --state open --search label:P1,P2 --limit 200 --json number,title,labels`, excluding any issue in `--cut-list` or carrying the `cut-list` label.
- `RELEASE_NOTES.md` prepends (or replaces an existing section for `<version>` before the first `---`) and validates the result with `release_bump::check_notes`.

**Why.** Keeps `xtask` free of new dependencies (using the existing `json` and `exec` modules), batches the common PR fetch into one `gh` call while still supporting arbitrarily large ranges via `gh pr view`, and makes re-runs idempotent on both `CHANGELOG.md` and `RELEASE_NOTES.md`.

**Dropped.**
- Calling `gh pr view` once per merged PR unconditionally: ~200 sequential subprocesses per cut would add avoidable latency.
- Calling GitHub REST/GraphQL directly or parsing without `gh`: forbidden by the issue's `gh`-only constraint.
- Replacing `RECOMMENDED.md` or `.claude/skills/release-cut/SKILL.md` in the same PR: `decisions` already handles `RECOMMENDED.md`, and keeping `SKILL.md` untouched avoids conflicting with sibling cut-speed PRs (#5349, #5364).

**Cost to change.** Two new modules (`xtask/src/release_notes.rs` and `xtask/src/release_notes_fmt.rs`) plus their tests; CLI dispatch is one line in `xtask/src/main.rs`.
