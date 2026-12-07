//! #5957: the Settings window works on a snapshot, as the kit's
//! Preferences window does. A choice shows at once and the per-user files
//! wait; Apply writes them and keeps the window open, OK writes them and
//! closes it, and Cancel, Esc and the app bar's gear put every setting of
//! every page back and write nothing that the window changed.
//! Gate map: covers ui::state_settings, ui::egui_app::settings_window.
//! Provenance: our own tests over our own window; no vendor material.

use super::*;

/// The values of every page, as the state holds them.
fn values(h: &H) -> (ColorVision, LineWidth, Antialias, bool, bool, bool, bool, bool) {
    let st = &h.state().state;
    (
        color_vision_of(&st.world),
        st.line_width,
        st.antialias,
        st.ground_shadow,
        st.show_gizmo_names,
        st.import_tool_holders,
        st.ai_chat.offline_only,
        st.check_for_updates,
    )
}

/// The two per-user files as they read now.
fn files(dir: &std::path::Path) -> (prefs::ViewPrefs, view::ViewPrefs) {
    (prefs::load(&dir.join(prefs::FILE_NAME)).0, view::load(&dir.join(view::FILE_NAME)).0)
}

/// Change one setting on every page that holds one.
fn change_every_page(h: &mut H) {
    tab(h, Section::Appearance);
    h.get_by_role_and_label(Role::ComboBox, settings::COLOR_VISION).click();
    h.run();
    h.get_by_label(ColorVision::Deutan.label()).click();
    h.run_steps(3);
    tab(h, Section::Graphics);
    h.get_by_label("3 pt").click();
    h.run_steps(2);
    h.get_by_label("Off").click();
    h.run_steps(2);
    h.get_by_label("Quality").click();
    h.run_steps(2);
    h.get_by_label(moved::SHOW_ORIGIN_NAMES).click();
    h.run_steps(2);
    tab(h, Section::Tools);
    h.get_by_label(moved::IMPORT_HOLDERS).click();
    h.run_steps(2);
    tab(h, Section::Ai);
    h.get_by_label(moved::OFFLINE_ONLY).click();
    h.run_steps(2);
    tab(h, Section::Updates);
    h.get_by_label(settings::CHECK_FOR_UPDATES).click();
    h.run_steps(2);
}

#[test]
fn cancel_puts_every_setting_back_and_writes_nothing() {
    let _g = snapshot_guard();
    let _restore = RestoreDark;
    let dir = temp_dir("cancel");
    let mut h = open_on(&dir, Section::Appearance);
    let before = values(&h);
    let files_before = files(&dir);
    change_every_page(&mut h);
    let changed = values(&h);
    assert_eq!(
        changed,
        (ColorVision::Deutan, LineWidth::Heavy, Antialias::Off, true, false, false, true, false),
        "every choice shows at once"
    );
    assert_eq!(files(&dir), files_before, "nothing is written while the window is open");
    press(&mut h, settings::CANCEL);
    assert!(!window_open(&h), "Cancel closes the window");
    assert_eq!(values(&h), before, "Cancel puts every setting back");
    assert_eq!(files(&dir), files_before, "no setting is kept on Cancel");
    assert!(h.state().state.pending.is_empty(), "a setting, never a command");
}

#[test]
fn escape_and_the_gear_close_as_cancel() {
    let dir = temp_dir("escape");
    let mut h = open_on(&dir, Section::Graphics);
    let before = values(&h);
    h.get_by_label("3 pt").click();
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!window_open(&h), "Esc closes the window");
    assert_eq!(values(&h), before, "Esc is Cancel");

    settings::open_at(&mut h.state_mut().state, Section::Graphics);
    h.run_steps(4);
    h.get_by_label("3 pt").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, SETTINGS).click();
    h.run_steps(3);
    assert!(!window_open(&h), "the gear closes the window");
    assert_eq!(values(&h), before, "the gear's close is Cancel");
    assert_eq!(view::load(&dir.join(view::FILE_NAME)).0.line_width, LineWidth::Normal, "nothing kept");
}

#[test]
fn apply_writes_moves_the_snapshot_and_keeps_the_window_open() {
    let dir = temp_dir("apply");
    let file = dir.join(view::FILE_NAME);
    let mut h = open_on(&dir, Section::Graphics);
    let apply = |h: &H| !window_button(h, settings::APPLY).accesskit_node().is_disabled();
    assert!(!apply(&h), "nothing changed: Apply has nothing to do");
    h.get_by_label("3 pt").click();
    h.run_steps(3);
    assert!(apply(&h), "a change enables Apply");
    press(&mut h, settings::APPLY);
    assert!(window_open(&h), "Apply keeps the window open");
    assert!(!apply(&h), "after Apply nothing is pending");
    assert_eq!(view::load(&file).0.line_width, LineWidth::Heavy, "kept on Apply");
    h.get_by_label("1 pt").click();
    h.run_steps(2);
    press(&mut h, settings::CANCEL);
    assert_eq!(h.state().state.line_width, LineWidth::Heavy, "Cancel goes back to the last Apply");
    assert_eq!(view::load(&file).0.line_width, LineWidth::Heavy);
}

#[test]
fn ok_writes_every_change_and_closes() {
    let _g = snapshot_guard();
    let _restore = RestoreDark;
    let dir = temp_dir("ok");
    let mut h = open_on(&dir, Section::Appearance);
    let dirty = h.state().state.history.is_dirty();
    change_every_page(&mut h);
    let changed = values(&h);
    press(&mut h, settings::OK);
    assert!(!window_open(&h), "OK closes the window");
    assert_eq!(values(&h), changed, "OK keeps every choice");
    let (p, v) = files(&dir);
    assert_eq!(
        (p.color_vision, v.line_width, v.antialias, v.ground_shadow, v.show_gizmo_names),
        (ColorVision::Deutan, LineWidth::Heavy, Antialias::Off, true, false)
    );
    assert_eq!((p.skip_tool_holders, p.ai_offline_only, p.check_for_updates), (true, true, false));
    assert_eq!(h.state().state.history.is_dirty(), dirty, "a setting is not an unsaved change");
}

#[test]
fn an_unchanged_window_writes_no_file() {
    let dir = temp_dir("untouched");
    let mut h = open_on(&dir, Section::Graphics);
    tab(&mut h, Section::Updates);
    press(&mut h, settings::OK);
    assert!(!dir.join(prefs::FILE_NAME).exists() && !dir.join(view::FILE_NAME).exists(), "nothing to write");
}

/// #4494: files written before the move show the same values in the new rows.
#[test]
fn old_files_show_the_moved_rows_with_the_same_values() {
    let dir = temp_dir("old-moved");
    std::fs::write(
        dir.join(prefs::FILE_NAME),
        r#"{"format":"camcraft-prefs/1","importToolHolders":false,"aiOfflineOnly":true}"#,
    )
    .expect("write prefs");
    std::fs::write(dir.join(view::FILE_NAME), r#"{"format":"camcraft-view/1","view":{"show_gizmo_names":false}}"#)
        .expect("write view");
    let mut h = shell_harness();
    h.state_mut().state.load_prefs_from(dir.join(prefs::FILE_NAME));
    h.state_mut().state.load_view_from(&dir.join(view::FILE_NAME));
    h.run();
    for (section, row) in [
        (Section::Graphics, moved::SHOW_ORIGIN_NAMES),
        (Section::Tools, moved::IMPORT_HOLDERS),
        (Section::Ai, moved::OFFLINE_ONLY),
    ] {
        settings::open_at(&mut h.state_mut().state, section);
        h.run_steps(4);
        let want = if row == moved::OFFLINE_ONLY { Toggled::True } else { Toggled::False };
        assert_eq!(row_check(&h, row).accesskit_node().toggled(), Some(want), "{row}");
    }
}
