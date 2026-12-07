//! #5957: the Settings window works on a snapshot, as SolidCraft's kit
//! Preferences window does (`solidcraft_ui_kit::prefs_window`). While the
//! window is open each choice shows at once, but the per-user files
//! (`prefs.json`, `view.json`) are held: Apply and OK write them, Cancel
//! (Esc, the title bar's close, the app bar's gear) puts every setting of
//! the window back as it was and writes nothing that the window changed.
//! None of these settings is a document command or on the undo history
//! (#877), so Apply makes no undo step.
//! Provenance: our own wiring of the kit's public `Host` trait (MIT OR
//! Apache-2.0 at the pinned rev; decision 655) over our own setters.

use std::sync::atomic::{AtomicBool, Ordering};

use camcraft_app::commands::{color_vision_of, theme_of};
use camcraft_app::schema::{ColorVision, ThemeRef};
use camcraft_app::update_check::ReleaseInfo;
use camcraft_app::view::{Antialias, LineWidth, UiScale};
use solidcraft_ui_kit::prefs_window;

use super::{ErrorScope, State};

/// Every setting that a page of the Settings window changes.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingValues {
    theme: ThemeRef,
    color_vision: ColorVision,
    ui_scale: UiScale,
    line_width: LineWidth,
    antialias: Antialias,
    ground_shadow: bool,
    ambient_occlusion: bool,
    show_gizmo_names: bool,
    import_tool_holders: bool,
    ai_offline_only: bool,
    check_for_updates: bool,
    viewport_toolbar: Option<Vec<String>>,
    /// The held cadmpeg path change (`None`: the file's path stands).
    cadmpeg: Option<Option<String>>,
}

/// What Cancel puts back: the values, and the update notice that turning
/// the update check off hides.
#[derive(Clone, Debug)]
pub struct SettingsSnapshot {
    values: SettingValues,
    update_notice: Option<ReleaseInfo>,
}

/// The hold on the per-user files while the Settings window is open: a
/// write asked for meanwhile is noted, and done at Apply, OK or Cancel.
#[derive(Debug, Default)]
pub struct PrefsHold {
    on: bool,
    prefs: AtomicBool,
    view: AtomicBool,
    cadmpeg: Option<Option<String>>,
}

impl PrefsHold {
    /// True (and the write noted) while the files are held.
    pub(super) fn skip_prefs(&self) -> bool {
        if self.on {
            self.prefs.store(true, Ordering::Relaxed);
        }
        self.on
    }

    pub(super) fn skip_view(&self) -> bool {
        if self.on {
            self.view.store(true, Ordering::Relaxed);
        }
        self.on
    }

    /// Hold a checked cadmpeg path change; false when nothing is held.
    pub(super) fn hold_cadmpeg(&mut self, path: Option<String>) -> bool {
        if self.on {
            self.cadmpeg = Some(path);
        }
        self.on
    }

    /// The held cadmpeg path change, if one is held.
    pub(super) fn cadmpeg(&self) -> Option<&Option<String>> {
        self.cadmpeg.as_ref()
    }
}

impl State {
    /// Hold the per-user files (the window is open).
    pub(crate) fn hold_prefs(&mut self) {
        self.prefs_hold.on = true;
    }

    /// Write what the hold kept back; `keep` holds again after (Apply).
    /// A refused write is named in the Issues card and returned.
    pub(crate) fn write_held_prefs(&mut self, keep: bool) -> Result<(), String> {
        self.prefs_hold.on = false;
        let mut result = Ok(());
        if let Some(path) = self.prefs_hold.cadmpeg.take()
            && let Err(why) = self.write_cadmpeg_path(path)
        {
            result = Err(why);
        }
        if self.prefs_hold.prefs.swap(false, Ordering::Relaxed) {
            self.persist_prefs();
        }
        if self.prefs_hold.view.swap(false, Ordering::Relaxed) {
            self.persist_view();
        }
        self.prefs_hold.on = keep;
        result
    }

    fn setting_values(&self) -> SettingValues {
        SettingValues {
            theme: theme_of(&self.world),
            color_vision: color_vision_of(&self.world),
            ui_scale: self.ui_scale,
            line_width: self.line_width,
            antialias: self.antialias,
            ground_shadow: self.ground_shadow,
            ambient_occlusion: self.ambient_occlusion,
            show_gizmo_names: self.show_gizmo_names,
            import_tool_holders: self.import_tool_holders,
            ai_offline_only: self.ai_chat.offline_only,
            check_for_updates: self.check_for_updates,
            viewport_toolbar: self.viewport_toolbar.clone(),
            cadmpeg: self.prefs_hold.cadmpeg.clone(),
        }
    }

    /// Put every setting of the window back as `snapshot` holds it. A
    /// theme or colour-vision mode that no longer passes its check (its
    /// file went away) cannot come back: that is named in the Issues card
    /// and returned, and the window stays open.
    fn restore_settings(&mut self, snapshot: &SettingsSnapshot) -> Result<(), String> {
        let s = &snapshot.values;
        let mut failed = Vec::new();
        if theme_of(&self.world) != s.theme {
            self.select_theme(s.theme.clone());
            if theme_of(&self.world) != s.theme {
                failed.push("colour theme");
            }
        }
        if color_vision_of(&self.world) != s.color_vision {
            self.select_color_vision(s.color_vision);
            if color_vision_of(&self.world) != s.color_vision {
                failed.push("colour vision");
            }
        }
        self.ui_scale = s.ui_scale;
        self.line_width = s.line_width;
        self.antialias = s.antialias;
        self.ground_shadow = s.ground_shadow;
        self.ambient_occlusion = s.ambient_occlusion;
        self.show_gizmo_names = s.show_gizmo_names;
        self.import_tool_holders = s.import_tool_holders;
        self.ai_chat.offline_only = s.ai_offline_only;
        self.check_for_updates = s.check_for_updates;
        if self.update_available.is_none() {
            self.update_available.clone_from(&snapshot.update_notice);
        }
        self.viewport_toolbar.clone_from(&s.viewport_toolbar);
        self.prefs_hold.cadmpeg.clone_from(&s.cadmpeg);
        self.persist_prefs();
        self.persist_view();
        if failed.is_empty() {
            return Ok(());
        }
        let why = format!("settings not put back: the {} no longer passes its check", failed.join(" and the "));
        self.refuse(ErrorScope::Setup, why.clone());
        Err(why)
    }
}

impl prefs_window::Host for State {
    type Snapshot = SettingsSnapshot;

    fn window(&mut self) -> &mut prefs_window::State<SettingsSnapshot> {
        &mut self.settings
    }

    fn window_ref(&self) -> &prefs_window::State<SettingsSnapshot> {
        &self.settings
    }

    fn take_snapshot(&self) -> SettingsSnapshot {
        SettingsSnapshot { values: self.setting_values(), update_notice: self.update_available.clone() }
    }

    fn matches(&self, snapshot: &SettingsSnapshot) -> bool {
        self.setting_values() == snapshot.values
    }

    fn restore(&mut self, snapshot: &SettingsSnapshot) -> Result<(), String> {
        self.restore_settings(snapshot)
    }

    fn apply(&mut self) -> Result<(), String> {
        self.write_held_prefs(true)?;
        self.status = "settings applied".to_owned();
        Ok(())
    }

    fn closed(&mut self) {
        // A refused write is already named in the Issues card.
        let _ = self.write_held_prefs(false);
    }
}
