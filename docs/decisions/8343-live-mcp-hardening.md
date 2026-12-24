## #8343 - Harden live MCP approvals, external program staging, session cap, and link challenge

**Decided:**
1. **Approval target binding (`live_approval_paths.rs`, `live_approval.rs`):** `ApprovalRequest` stores the `resolved: Vec<PathBuf>` produced by `describe` (via `resolved_targets`). `resolve` also refuses dangling symbolic links. When the caller repeats an approved call, `gate` re-resolves those targets against `window.base`, consumes the grant, and refuses if any resolved target differs from what the operator saw.
2. **External MCP binary staging (`external_trust.rs`, `external_client.rs`):** `resolve_trusted` reads the program once while computing SHA-256, writes the verified bytes to a fresh private temp directory (Unix mode `0700` on dir and file, preserving the original file extension for Windows), and returns a `VerifiedProgram` RAII guard held after `process` in `ExternalClient` so the child exits before cleanup.
3. **Tokenless live session cap (`listen.rs`):** Tokenless live port sessions enforce `MAX_SESSION` (30 minutes) whenever idle expiry is enabled, preventing a client sending keep-alive lines inside every idle window from holding the port indefinitely.
4. **Server challenge nonce (`link.rs`, `listen.rs`, `link_client.rs`):** On accept, the UI link sends a fresh `RandomState`-seeded `challenge` nonce. Clients answer with `hello_line_with_challenge`, and the server checks `hello_matches_challenge` (requiring proof over `client_nonce:server_nonce` and rejecting plaintext `token` fallback and replays from other sessions).

**Why:** Closes all four same-user local hardening gaps reported in #8343 with minimal cross-platform changes and no new dependencies.

**Dropped:**
- Requiring Unix-only `O_NOFOLLOW` or `fexecve`: this repo builds on Windows, macOS, and Linux; staging the verified bytes in a private directory and re-resolving approval targets works on all three.
- Keeping plaintext `token` fallback in `hello_matches_challenge`: would bypass the server nonce replay protection.

**Cost / Change later:** Self-contained changes in `crates/app/src/mcp/`. Both ends of the UI link (`listen.rs` and `link_client.rs`) must match the challenge handshake (as they ship together in the same binary).
