//! The words that SolidCraft's kit reads by id. The kit has no text of
//! its own for them (its host installs the catalog), so without one a
//! control reads its id. The kit keeps the FIRST catalog list installed in
//! a process and ignores a later one, so CamCraft has exactly one list:
//! this file. Each kit surface adds its ids to `ENGLISH` and to `KIT_IDS`
//! here, never a catalog of its own. #5963: the view compass's hover
//! text. #5958: the close button of the kit `Window`'s title row (the
//! Post dialog, the tool library).
//! Provenance: our own words for the ids that the kit's public API asks
//! for; no SolidCraft catalog text copied.

use solidcraft_ui_text::Catalog;

/// The word of the kit window's close button (`ui.close`): its AccessKit
/// name. "Close window", so it never reads like a footer's Close. The
/// tests find the button by it; `ENGLISH` holds the same word.
#[cfg(test)]
pub(crate) const KIT_CLOSE: &str = "Close window";

/// The one English list, one block of ids for each kit surface.
const ENGLISH: &str = r#"{
  "ui.view_compass_tip": "View from {axis}. Click again to reverse. Drag to orbit.",
  "ui.close": "Close window"
}"#;

/// Every id that a kit surface CamCraft draws reads, by surface. The test
/// below holds each one to a word, so no control shows a raw id.
#[cfg(test)]
const KIT_IDS: &[(&str, &[&str])] = &[
    ("View compass (view_compass, #5963)", &["ui.view_compass_tip"]),
    ("Kit window title row (Window, #5958)", &["ui.close"]),
];

static EN: Catalog = Catalog::new("en", "English", ENGLISH);
static CATALOGS: [&Catalog; 1] = [&EN];

/// Install the catalog before the kit reads its first message. Every kit
/// surface calls this; the list is the same each time.
pub(crate) fn ensure_installed() {
    solidcraft_ui_text::install(&CATALOGS);
}

#[cfg(test)]
mod tests {
    use super::KIT_IDS;

    /// Every `.rs` file of the crate's sources, with its text.
    fn sources() -> Vec<(std::path::PathBuf, String)> {
        let mut out = Vec::new();
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    out.push((path, text));
                }
            }
        }
        out
    }

    /// The kit keeps the first catalog list installed: one install, here,
    /// so no surface's words can lose to another list.
    #[test]
    fn the_catalog_is_installed_from_one_place() {
        let call = ["solidcraft_ui_text", "::install("].concat();
        let places: Vec<_> = sources()
            .into_iter()
            .filter(|(_, text)| text.contains(&call))
            .map(|(path, _)| path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
            .collect();
        assert_eq!(places, ["kit_text.rs"], "one catalog list for the process");
    }

    #[test]
    fn every_kit_id_we_draw_reads_as_a_word() {
        super::ensure_installed();
        for id in KIT_IDS.iter().flat_map(|(_, ids)| ids.iter()) {
            let text = solidcraft_ui_text::tr_by_id(id);
            assert!(text != *id && !text.trim().is_empty(), "the kit id {id:?} has no word: it would show raw");
        }
        assert_eq!(solidcraft_ui_text::tr_by_id("ui.close"), super::KIT_CLOSE, "the close word is the one the tests name");
    }
}
