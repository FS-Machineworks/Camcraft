//! What a refused post says about the NC file at its target (#6239): a refusal
//! writes nothing, so a file already there is from an earlier post. Provenance:
//! our own wording over the all-or-nothing write of `posting_write` (#5852).

use std::fmt::Display;
use std::path::Path;

/// A rollback that failed leaves a previous file out of place; the error text
/// already says so, and a "unchanged" clause would then be false.
const NOT_RESTORED: &str = "not all restored";

/// `reason` with one clause on the file at `target` (one program, or the stem
/// of a set of programs): it was not written, and a file there is the old one.
pub fn refused(reason: impl Display, target: &Path) -> String {
    let reason = reason.to_string();
    if reason.contains(NOT_RESTORED) {
        return reason;
    }
    let note = if target.exists() {
        format!("nothing was written; the NC file at {} is unchanged, from an earlier post", target.display())
    } else {
        format!("nothing was written to {}", target.display())
    };
    format!("{reason} ({note})")
}

/// [`refused`] for a post of one file per operation into `dir`: nothing was
/// written, and files of an earlier post stay there, none removed.
pub fn refused_in_folder(reason: impl Display, dir: &Path) -> String {
    let reason = reason.to_string();
    if reason.contains(NOT_RESTORED) {
        return reason;
    }
    format!("{reason} (nothing was written to {}; NC files there from an earlier post are unchanged)", dir.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_file_is_named_as_unchanged_and_from_an_earlier_post() {
        let dir = tempfile::tempdir().expect("temp dir");
        let old = dir.path().join("job.nc");
        std::fs::write(&old, "OLD").expect("old file");
        let text = refused("no operations to post", &old);
        assert!(text.starts_with("no operations to post ("), "{text}");
        assert!(text.contains(&old.display().to_string()), "{text}");
        assert!(text.contains("unchanged, from an earlier post"), "{text}");
        assert_eq!(std::fs::read_to_string(&old).expect("read"), "OLD");
    }

    #[test]
    fn a_missing_file_is_not_called_old() {
        let dir = tempfile::tempdir().expect("temp dir");
        let text = refused("no operations to post", &dir.path().join("none.nc"));
        assert!(text.contains("nothing was written to"), "{text}");
        assert!(!text.contains("earlier post"), "{text}");
    }

    #[test]
    fn a_folder_post_says_earlier_files_stay() {
        let text = refused_in_folder("post blocked - x", Path::new("out"));
        assert!(text.contains("out") && text.contains("from an earlier post are unchanged"), "{text}");
    }

    #[test]
    fn a_failed_restore_gets_no_unchanged_clause() {
        let why = "cannot write a: x; the previous files were not all restored: b";
        assert_eq!(refused(why, Path::new("a")), why);
        assert_eq!(refused_in_folder(why, Path::new("a")), why);
    }
}
