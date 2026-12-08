//! Provenance: our own theme vocabulary tests for the form geometry keys (#2067).
//! Gate map (M4.4): covers ui::egui_app::theme_files, ui::egui_app::theme.

use super::*;

const FORM_KEYS: [&str; 6] = ["form_label_w", "form_ctrl_w", "form_group_gap", "form_grid_gap_y", "form_group_inset", "button_h"];

fn theme_with(geometry: &str) -> tf::Theme {
    let text = format!(
        r#"{{"format":"camcraft-theme/1","descriptor":{{"name":"Form"}},"base":"dark","geometry":{{{geometry}}}}}"#
    );
    tf::parse_text(&text, "form").unwrap_or_else(|e| panic!("the form keys must load: {e}"))
}

/// Each form key is a known geometry key: it loads with no note.
#[test]
fn form_tokens_are_known_geometry_keys() {
    for key in FORM_KEYS {
        assert!(tf::GEOM_NAMES.contains(&key), "{key} is not in the geometry vocabulary");
    }
    let theme = theme_with(
        r#""form_label_w":200,"form_ctrl_w":140,"form_group_gap":10,"form_grid_gap_y":8,"form_group_inset":5,"button_h":30"#,
    );
    assert!(theme.notes.is_empty(), "notes: {:?}", theme.notes);
    assert_ne!(theme.tokens, Tokens::DARK, "the keys change the table");
}

/// Hostile values load clamped, not refused and not reported as unknown;
/// a theme that names each key at its default is the dark table itself.
#[test]
fn form_tokens_clamp_hostile_values() {
    let theme = theme_with(
        r#""form_label_w":5000,"form_ctrl_w":-9,"form_group_gap":999,"form_grid_gap_y":-1,"form_group_inset":1e9,"button_h":-9"#,
    );
    assert!(theme.notes.is_empty(), "notes: {:?}", theme.notes);
    let defaults = theme_with(
        r#""form_label_w":120,"form_ctrl_w":96,"form_group_gap":6,"form_grid_gap_y":4,"form_group_inset":2,"button_h":24"#,
    );
    assert!(defaults.notes.is_empty(), "notes: {:?}", defaults.notes);
    assert_eq!(defaults.tokens, Tokens::DARK, "the dark table holds the old constants");
}
