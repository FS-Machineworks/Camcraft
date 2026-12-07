//! The words that SolidCraft's kit reads by id (#5953): the report card's
//! Delete / Report / Copy details and the viewport status's close and
//! details buttons. The kit has no text of its own for them (its host
//! installs the catalog), so without one a button reads its id.
//! CamCraft installs a small English catalog of its own words. The kit
//! draws a Delete button on its report card and a close button on its
//! status pill and lets a host neither hide nor disable them; an issue
//! cannot be deleted or cleared, so those two ids say so in words (the
//! name a screen reader hears and the hover), and the status line says it
//! again on a click (`issues_card::draw_row`, `workspace::issues_fold`).
//! Provenance: our own words for the ids that the kit's public API asks
//! for; no SolidCraft catalog text copied.

use solidcraft_ui_text::Catalog;

/// The ids the Issues card and its pill ask for.
const ENGLISH: &str = r#"{
  "ui.delete": "Delete - not available for issues",
  "ui.crash_card.report": "Report",
  "ui.crash_card.copy_details": "Copy details",
  "ui.viewport_status_clear": "{name} cannot be cleared",
  "ui.viewport_status_clear_hint": "Issues go when their cause is fixed",
  "ui.viewport_status_key": "Details of {name}"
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
        assert_eq!(solidcraft_ui_text::tr_by_id("ui.crash_card.report"), "Report");
        assert_eq!(solidcraft_ui_text::tr_by_id("ui.delete"), "Delete - not available for issues");
        assert_eq!(solidcraft_ui_text::format("ui.viewport_status_clear", &[("name", "Issues")]), "Issues cannot be cleared");
        let hint = solidcraft_ui_text::format("ui.viewport_status_clear_hint", &[("name", "Issues")]);
        assert!(!hint.contains("Esc"), "no key is wired: {hint}");
    }
}
