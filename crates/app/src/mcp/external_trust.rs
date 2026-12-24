//! What an external MCP server must pass before it starts and before each
//! request (#5179): the chat turn's reach, and the program the person trusted.
//! Provenance: our own design, specced from issue #5179; SHA-256 per FIPS 180-4 (`camcraft_kernel`).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::prefs::ExternalMcpServer;

/// How much of a program file is read at a time for its digest.
const READ_CHUNK: usize = 1 << 16;
static COPY_SEQ: AtomicU64 = AtomicU64::new(0);

/// A private copy of the verified external MCP executable (#8343).
/// Kept alive while the child runs and removed when dropped (after the
/// child process has exited).
pub(super) struct VerifiedProgram {
    path: PathBuf,
    dir: PathBuf,
}

impl VerifiedProgram {
    pub(super) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for VerifiedProgram {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_dir(&self.dir);
    }
}

/// The chat turn that wants an external server. It has no `Default` on
/// purpose: each caller states each field, so no field is forgotten open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    /// The model of the turn is a cloud model.
    pub cloud_model: bool,
    /// The chat's offline-only switch is on.
    pub offline_only: bool,
    /// The chat is in its read-only mode.
    pub read_only: bool,
}

/// Why this turn may not use a server, checked before each request.
/// Offline-only refuses each external server: CamCraft cannot see where an
/// external program sends its data.
pub(super) fn admit_turn(allow_cloud_data: bool, reach: &Reach) -> Result<(), String> {
    if reach.read_only {
        return Err("the chat is read-only: no external tool runs".into());
    }
    if reach.offline_only {
        return Err("the chat is offline-only: no external server runs".into());
    }
    if reach.cloud_model && !allow_cloud_data {
        return Err("this server's data may not go to a cloud model".into());
    }
    Ok(())
}

/// Verify `server`'s program against `trustedHash` and write those exact
/// verified bytes to a private file so the executed binary cannot be
/// swapped after hashing (#8343). The answer never holds the command.
pub(super) fn resolve_trusted(server: &ExternalMcpServer) -> Result<VerifiedProgram, String> {
    let id = &server.id;
    let Some(trusted) = server.trusted_hash.as_deref() else {
        return Err(format!("the external MCP server '{id}' has no trusted hash: its program was never trusted"));
    };
    let program = resolve(&server.command).map_err(|why| format!("the external MCP server '{id}': {why}"))?;
    let (bytes, hash) = read_and_hash(&program).map_err(|why| format!("the program of '{id}' is not readable: {why}"))?;
    if hash != trusted {
        return Err(format!("the program of '{id}' is not the one that was trusted: its SHA-256 differs"));
    }
    write_private_copy(&program, &bytes)
        .map_err(|why| format!("cannot stage verified program for '{id}': {why}"))
}

/// A full path as it is; a bare name on `PATH`. A relative path with a
/// folder in it would depend on CamCraft's working folder, so it is refused.
fn resolve(command: &str) -> Result<PathBuf, String> {
    let path = Path::new(command);
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    if command.contains(['/', '\\']) || path.components().count() != 1 {
        return Err("the command is a relative path; give a full path or a bare program name".into());
    }
    let dirs = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&dirs)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names(command).into_iter().map(move |name| dir.join(name)))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| "its program is not on PATH".into())
}

/// The file names that a bare command can have: on Windows also with each
/// ending of `PATHEXT`.
fn names(command: &str) -> Vec<String> {
    let mut out = vec![command.to_owned()];
    if cfg!(windows) {
        let endings = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        out.extend(endings.split(';').filter(|e| !e.is_empty()).map(|e| format!("{command}{e}")));
    }
    out
}

/// Read a file once, returning its bytes and lower-case SHA-256 hex.
fn read_and_hash(path: &Path) -> Result<(Vec<u8>, String), String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hash = camcraft_geometry::solidcraft::Sha256::new();
    let mut bytes = Vec::new();
    let mut buf = vec![0u8; READ_CHUNK];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        match buf.get(..n) {
            Some([]) | None => break,
            Some(got) => {
                hash.update(got);
                bytes.extend_from_slice(got);
            }
        }
    }
    Ok((bytes, hash.finish_hex()))
}

/// Write `bytes` to a fresh private temp directory (0700 on Unix), keeping
/// the source extension so Windows can run `.exe`/`.cmd`/`.bat`.
fn write_private_copy(source: &Path, bytes: &[u8]) -> Result<VerifiedProgram, String> {
    let seq = COPY_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("camcraft-mcp-{}-{nanos}-{seq}", std::process::id()));
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| {
            let _ = std::fs::remove_dir(&dir);
            e.to_string()
        })?;
    }
    let ext = source.extension().and_then(|e| e.to_str()).filter(|e| !e.is_empty());
    let name = match ext {
        Some(e) => format!("server.{e}"),
        None => "server".to_owned(),
    };
    let path = dir.join(name);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o700);
    }
    let res = opts.open(&path).and_then(|mut f| f.write_all(bytes));
    if let Err(e) = res {
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
        return Err(e.to_string());
    }
    Ok(VerifiedProgram { path, dir })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_trusted_copies_verified_bytes_and_removes_on_drop() {
        let dir = std::env::temp_dir().join(format!("camcraft-8343-trust-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let exe = dir.join("tool.bin");
        let original = b"verified-payload";
        std::fs::write(&exe, original).expect("write");
        let mut h = camcraft_geometry::solidcraft::Sha256::new();
        h.update(original);
        let server = ExternalMcpServer {
            id: "s".into(),
            command: exe.display().to_string(),
            trusted_hash: Some(h.finish_hex()),
            ..Default::default()
        };
        let staged = resolve_trusted(&server).expect("trusted");
        // Replacing the original path after verification cannot affect the staged copy.
        std::fs::write(&exe, b"tampered-payload").expect("overwrite");
        assert_eq!(std::fs::read(staged.path()).expect("read copy"), original);
        assert_ne!(staged.path(), exe.as_path());
        let copy_path = staged.path().to_path_buf();
        drop(staged);
        assert!(!copy_path.exists(), "staged copy must be removed on drop");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
