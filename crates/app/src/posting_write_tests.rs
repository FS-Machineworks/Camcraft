//! Tests of the NC file writers (#5852): a failed publication keeps the
//! previous output set byte for byte, and a good one writes every file.

use super::{write_all, write_one, write_one_with};
use std::path::{Path, PathBuf};

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().expect("temp folder")
}

/// Every entry of `dir`, sorted, hidden scratch folders and temp files included.
fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("read file")
}

/// A destination that no file can be renamed onto: a folder with a marker inside.
fn blocked(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::create_dir(&path).expect("blocking folder");
    std::fs::write(path.join("marker"), "keep").expect("marker");
    path
}

fn assert_blocked_untouched(path: &Path) {
    assert!(path.is_dir(), "{} is still a folder", path.display());
    assert_eq!(read(&path.join("marker")), "keep", "the folder's content is untouched");
}

#[test]
fn two_replacements_succeed() {
    let tmp = folder();
    let dir = tmp.path();
    let (a, b) = (dir.join("job_1.nc"), dir.join("job_2.nc"));
    std::fs::write(&a, "OLD A").expect("old a");
    std::fs::write(&b, "OLD B").expect("old b");
    write_all(dir, "job", &[(&a, "NEW A"), (&b, "NEW B")]).expect("both written");
    assert_eq!((read(&a), read(&b)), ("NEW A".to_string(), "NEW B".to_string()));
    assert_eq!(listing(dir), ["job_1.nc", "job_2.nc"], "no scratch or backup left");
}

#[test]
fn a_failure_at_the_second_destination_keeps_the_first_program() {
    let tmp = folder();
    let dir = tmp.path();
    let a = dir.join("job_1.nc");
    std::fs::write(&a, "OLD A\nG0 X0\n").expect("old a");
    let b = blocked(dir, "job_2.nc");
    let err = write_all(dir, "job", &[(&a, "NEW A"), (&b, "NEW B")]).expect_err("the second rename fails");
    assert!(err.contains("job_2.nc"), "the failing file is named: {err}");
    assert_eq!(read(&a), "OLD A\nG0 X0\n", "the first program keeps its original bytes");
    assert_blocked_untouched(&b);
    assert_eq!(listing(dir), ["job_1.nc", "job_2.nc"], "no scratch or backup left");
}

#[test]
fn a_mixed_set_of_new_and_existing_files_rolls_back_exactly() {
    let tmp = folder();
    let dir = tmp.path();
    let (a, b) = (dir.join("job_1.nc"), dir.join("job_2.nc"));
    std::fs::write(&a, "OLD A").expect("old a");
    let c = blocked(dir, "job_3.nc");
    let err = write_all(dir, "job", &[(&a, "NEW A"), (&b, "NEW B"), (&c, "NEW C")]).expect_err("the third fails");
    assert!(err.contains("job_3.nc"), "named: {err}");
    assert_eq!(read(&a), "OLD A", "the existing file is restored");
    assert!(!b.exists(), "the new file is removed again");
    assert_blocked_untouched(&c);
    assert_eq!(listing(dir), ["job_1.nc", "job_3.nc"], "the previous set, nothing else");

    // The same mix without the blocker writes both.
    write_all(dir, "job", &[(&a, "NEW A"), (&b, "NEW B")]).expect("written");
    assert_eq!((read(&a), read(&b)), ("NEW A".to_string(), "NEW B".to_string()));
    assert_eq!(listing(dir), ["job_1.nc", "job_2.nc", "job_3.nc"]);
}

#[test]
fn a_failure_at_the_first_destination_touches_nothing() {
    let tmp = folder();
    let dir = tmp.path();
    let a = blocked(dir, "job_1.nc");
    let b = dir.join("job_2.nc");
    std::fs::write(&b, "OLD B").expect("old b");
    write_all(dir, "job", &[(&a, "NEW A"), (&b, "NEW B")]).expect_err("the first fails");
    assert_blocked_untouched(&a);
    assert_eq!(read(&b), "OLD B");
    assert_eq!(listing(dir), ["job_1.nc", "job_2.nc"]);
}

#[test]
fn a_single_program_replaces_the_old_one() {
    let tmp = folder();
    let dir = tmp.path();
    let a = dir.join("job.nc");
    std::fs::write(&a, "OLD").expect("old");
    write_one(&a, "NEW").expect("written");
    assert_eq!(read(&a), "NEW");
    write_one(&dir.join("fresh.nc"), "FRESH").expect("a new file");
    assert_eq!(listing(dir), ["fresh.nc", "job.nc"], "no temp file left");
}

#[test]
fn a_failed_single_write_keeps_the_old_program() {
    let tmp = folder();
    let dir = tmp.path();
    let a = dir.join("job.nc");
    std::fs::write(&a, "OLD\nG0 X0\n").expect("old");
    let err = write_one_with(&a, "NEW", |_, _| Err(std::io::Error::other("disk full"))).expect_err("refused");
    assert!(err.contains("job.nc") && err.contains("disk full"), "named: {err}");
    assert_eq!(read(&a), "OLD\nG0 X0\n", "the old program keeps its bytes");
    assert_eq!(listing(dir), ["job.nc"], "the temp file is removed");

    // A folder at the destination refuses and stays as it was.
    let b = blocked(dir, "folder.nc");
    write_one(&b, "NEW").expect_err("a folder is no program");
    assert_blocked_untouched(&b);
    assert_eq!(listing(dir), ["folder.nc", "job.nc"]);
}
