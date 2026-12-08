//! The words that SolidCraft's kit reads by id. The kit has no text of
//! its own for them (its host installs the catalog), so without one a
//! control reads its id. The kit keeps the FIRST catalog list installed in
//! a process and ignores a later one, so CamCraft has exactly one list:
//! this file. Each kit surface adds its ids to `ENGLISH` and to `KIT_IDS`
//! here, never a catalog of its own. #5963: the view compass's hover
//! text. #6087: the Post dialog's close button. #5957: the Settings
//! window (the kit's Preferences window): its search field, its empty
//! result, Restore page defaults and the title bar's close button.
//! Provenance: our own words for the ids that the kit's public API asks
//! for; no SolidCraft catalog text copied.

use solidcraft_ui_text::Catalog;

/// The one English list, one block of ids for each kit surface.
const ENGLISH: &str = r#"{
  "ui.view_compass_tip": "View from {axis}. Click again to reverse. Drag to orbit.",
  "prefs.search": "Search settings",
  "prefs.search_empty": "No setting matches",
  "prefs.restore_page_defaults": "Restore page defaults",
  "ui.close": "Close"
}"#;

/// Every id that a kit surface CamCraft draws reads, by surface. The test
/// below holds each one to a word, so no control shows a raw id.
#[cfg(test)]
const KIT_IDS: &[(&str, &[&str])] = &[
    ("View compass (view_compass, #5963)", &["ui.view_compass_tip"]),
    ("Post dialog (panel::Window, #6087)", &["ui.close"]),
    ("Settings window (prefs_window, #5957)", &["prefs.search", "prefs.search_empty", "prefs.restore_page_defaults", "ui.close"]),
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

    /// The string ids that CamCraft's own code passes to the kit's text
    /// calls (`tr_by_id`, `tr_label`, `format`).
    fn ids_in_our_calls() -> Vec<String> {
        let mut out = Vec::new();
        for (_, text) in sources() {
            for call in ["solidcraft_ui_text::tr_by_id(\"", "solidcraft_ui_text::tr_label(\"", "solidcraft_ui_text::format(\""] {
                for part in text.split(call).skip(1) {
                    if let Some((id, _)) = part.split_once('"') {
                        out.push(id.to_owned());
                    }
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
        let ours = ids_in_our_calls();
        let listed = KIT_IDS.iter().flat_map(|(_, ids)| ids.iter().map(|id| (*id).to_owned()));
        for id in listed.chain(ours) {
            let text = solidcraft_ui_text::tr_by_id(&id);
            assert!(text != id && !text.trim().is_empty(), "the kit id {id:?} has no word: it would show raw");
        }
        assert_eq!(solidcraft_ui_text::tr_by_id("prefs.search"), "Search settings");
        assert_eq!(solidcraft_ui_text::tr_by_id("prefs.restore_page_defaults"), "Restore page defaults");
    }
}
