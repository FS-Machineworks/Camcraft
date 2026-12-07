//! The words that SolidCraft's kit reads by id. The kit has no text of
//! its own for them (its host installs the catalog), so without one a
//! control reads its id. CamCraft installs a small English catalog of its
//! own words. #5957: the Settings window (the kit's Preferences window):
//! its search field, its empty result, Restore page defaults and the
//! title bar's close button.
//! Provenance: our own words for the ids that the kit's public API asks
//! for; no SolidCraft catalog text copied.

use solidcraft_ui_text::Catalog;

/// The ids the Settings window asks for.
const ENGLISH: &str = r#"{
  "prefs.search": "Search settings",
  "prefs.search_empty": "No setting matches",
  "prefs.restore_page_defaults": "Restore page defaults",
  "ui.close": "Close"
}"#;

static EN: Catalog = Catalog::new("en", "English", ENGLISH);
static CATALOGS: [&Catalog; 1] = [&EN];

/// Install the catalog before the kit reads its first message. The kit's
/// install is process-wide and keeps the first list.
pub(crate) fn ensure_installed() {
    solidcraft_ui_text::install(&CATALOGS);
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_kit_reads_our_words_for_its_ids() {
        super::ensure_installed();
        assert_eq!(solidcraft_ui_text::tr_by_id("prefs.search"), "Search settings");
        assert_eq!(solidcraft_ui_text::tr_by_id("prefs.restore_page_defaults"), "Restore page defaults");
        assert_eq!(solidcraft_ui_text::tr_by_id("prefs.search_empty"), "No setting matches");
    }
}
