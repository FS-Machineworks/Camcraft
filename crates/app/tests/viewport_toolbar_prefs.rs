//! #5892: the floating viewport toolbar's buttons are a per-user preference
//! (`viewportToolbar`, command-table ids): written only when the person
//! changed the bar, read back in order, and an older file without the key
//! still loads as "no choice".
//!
//! Provenance: our own tests, specced from issue #5892's "Done means".
//!
//! Gate map: covers app::prefs.

use camcraft_app::prefs::{self, FILE_NAME, ViewPrefs};

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("camcraft_toolbar_prefs_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("make the test folder");
    d
}

#[test]
fn the_toolbar_choice_survives_a_restart_in_order() {
    let path = dir("order").join(FILE_NAME);
    let ids: Vec<String> = ["view.top", "inspect.frame", "operation.run"].map(String::from).to_vec();
    let chosen = ViewPrefs { viewport_toolbar: Some(ids.clone()), ..ViewPrefs::default() };
    prefs::save(&path, &chosen).expect("save");
    let (back, note) = prefs::load(&path);
    assert_eq!(note, None);
    assert_eq!(back.viewport_toolbar, Some(ids));
    assert_eq!(back, chosen);
}

#[test]
fn no_choice_writes_no_key_and_an_empty_bar_is_kept() {
    assert!(!ViewPrefs::default().to_json().contains("viewportToolbar"), "the default is the absent key");
    let empty = ViewPrefs { viewport_toolbar: Some(Vec::new()), ..ViewPrefs::default() };
    let (back, _) = ViewPrefs::from_json(&empty.to_json()).expect("reads back");
    assert_eq!(back.viewport_toolbar, Some(Vec::new()), "an empty bar is a choice");
    let (old, notes) = ViewPrefs::from_json(r#"{"format":"camcraft-prefs/1"}"#).expect("an older file");
    assert_eq!((old.viewport_toolbar, notes.is_empty()), (None, true));
}
