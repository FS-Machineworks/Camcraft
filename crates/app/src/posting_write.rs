//! Publication of posted NC files (#5852): one program, or a whole set
//! of programs, replaces the previous output only when every write
//! succeeds. A failure returns an error and leaves the previous files
//! byte for byte; a half-written program never stands at a destination.
//!
//! Provenance: our own design (issue #5852). The same-folder temp file
//! renamed over its target is the general atomic-replace technique of
//! POSIX `rename(2)` and Win32 `MoveFileEx`, as the project save uses.

use super::per_op::sanitise;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A fresh number for scratch names in this process.
fn next_number() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The folder a destination lives in (`.` for a bare file name).
fn folder_of(path: &Path) -> &Path {
    match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
}

/// Write `text` to a new file at `path` and flush it to the disk.
fn write_synced(path: &Path, text: &str) -> io::Result<()> {
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()
}

/// Write one program to `path` atomically: a temp file beside it, then
/// renamed over it. On any failure the temp file is removed and the
/// previous file at `path` stays as it was.
pub(super) fn write_one(path: &Path, text: &str) -> Result<(), String> {
    write_one_with(path, text, |tmp, path| std::fs::rename(tmp, path))
}

/// [`write_one`] with the final step given, so a test can make it fail.
fn write_one_with(
    path: &Path,
    text: &str,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> Result<(), String> {
    let name = path.file_name().ok_or_else(|| format!("{}: no file name", path.display()))?;
    let tmp = folder_of(path).join(format!(".{}.camcraft-tmp-{}-{}", name.to_string_lossy(), std::process::id(), next_number()));
    let wrote = write_synced(&tmp, text).and_then(|()| publish(&tmp, path));
    wrote.map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot write {}: {e}", path.display())
    })
}

/// One destination of a set while it is published.
struct Slot<'a> {
    path: &'a Path,
    /// Where its previous file was set aside, if it had one.
    backup: Option<PathBuf>,
    /// The new program stands at `path`.
    placed: bool,
}

/// A new scratch folder beside the targets; an existing one is never
/// reused, because it can hold the previous files of an earlier run.
fn new_scratch(dir: &Path, program: &str) -> Result<PathBuf, String> {
    let stem = sanitise(program, "program");
    let mut last = None;
    for _ in 0..16 {
        let scratch = dir.join(format!(".{stem}.camcraft-post-{}-{}", std::process::id(), next_number()));
        match std::fs::create_dir(&scratch) {
            Ok(()) => return Ok(scratch),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(format!("cannot write into {}: {e}", dir.display())),
        }
    }
    let why = last.map_or_else(String::new, |e| e.to_string());
    Err(format!("cannot write into {}: no free scratch folder: {why}", dir.display()))
}

/// Move the file at `path` (not a folder) to `backup`; `None` when there
/// is nothing to keep.
fn set_aside(path: &Path, backup: PathBuf) -> io::Result<Option<PathBuf>> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(None), // the rename onto it fails; nothing moved
        Ok(_) => std::fs::rename(path, &backup).map(|()| Some(backup)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Write every file or none: all into a scratch folder beside the
/// targets, then each previous file set aside and the new one renamed
/// into place. A failure puts every previous file back, removes the new
/// ones and returns the error, so the folder holds the previous set.
pub(super) fn write_all(dir: &Path, program: &str, files: &[(&Path, &str)]) -> Result<(), String> {
    let scratch = new_scratch(dir, program)?;
    let staged = files.iter().enumerate().try_for_each(|(i, (path, text))| {
        path.file_name().ok_or_else(|| format!("{}: no file name", path.display()))?;
        write_synced(&scratch.join(format!("new-{i}")), text).map_err(|e| format!("cannot write {}: {e}", path.display()))
    });
    if let Err(err) = staged {
        let _ = std::fs::remove_dir_all(&scratch);
        return Err(err);
    }
    let mut slots: Vec<Slot> = Vec::with_capacity(files.len());
    for (i, (path, _)) in files.iter().enumerate() {
        let backup = match set_aside(path, scratch.join(format!("old-{i}"))) {
            Ok(backup) => backup,
            Err(e) => return Err(roll_back(&scratch, &slots, format!("cannot write {}: {e}", path.display()))),
        };
        let placed = std::fs::rename(scratch.join(format!("new-{i}")), path);
        slots.push(Slot { path, backup, placed: placed.is_ok() });
        if let Err(e) = placed {
            return Err(roll_back(&scratch, &slots, format!("cannot write {}: {e}", path.display())));
        }
    }
    // Every file is in place: the scratch folder holds only the previous
    // set now. One left behind is untidy, not a wrong program.
    let _ = std::fs::remove_dir_all(&scratch);
    Ok(())
}

/// Put the previous set back, last slot first, and return `err` - with
/// every step that failed named, and the scratch folder kept so that no
/// previous file is lost.
fn roll_back(scratch: &Path, slots: &[Slot], err: String) -> String {
    let mut failed = Vec::new();
    for slot in slots.iter().rev() {
        let undone = match &slot.backup {
            Some(backup) => std::fs::rename(backup, slot.path),
            None if slot.placed => std::fs::remove_file(slot.path),
            None => Ok(()),
        };
        if let Err(e) = undone {
            failed.push(format!("{}: {e}", slot.path.display()));
        }
    }
    if failed.is_empty() {
        let _ = std::fs::remove_dir_all(scratch);
        return err;
    }
    format!(
        "{err}; the previous files were not all restored ({}); they are kept in {}",
        failed.join("; "),
        scratch.display()
    )
}

#[cfg(test)]
#[path = "posting_write_tests.rs"]
mod tests;
