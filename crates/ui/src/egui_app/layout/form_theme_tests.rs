//! #2067: the form's label column, grid row gap, group gap and the action
//! bar's button height come from the theme in force, and the built-in
//! dark table keeps today's numbers. The themes are worn through the
//! file loader, the way a user wears one.
//! Provenance: our own layout tests of our own theme keys.

use egui::{Context, Pos2, RawInput, Rect, Ui, Vec2};

use super::{Action, ActionKind, BarInks, action_bar, group, prop_grid, prop_row};
use crate::egui_app::{theme, theme_files};

/// Wear a dark-based theme file whose geometry is `geometry` (JSON members).
/// A file that the loader refuses leaves the dark table on: the layout
/// assertions then say what the form drew.
fn wear(geometry: &str) {
    let text = format!(
        r#"{{"format":"camcraft-theme/1","descriptor":{{"name":"Form"}},"base":"dark","geometry":{{{geometry}}}}}"#
    );
    let tokens = theme_files::parse_text(&text, "form").map_or(theme::Tokens::DARK, |t| t.tokens);
    theme::set_current(&tokens);
}

/// Draw `add` for three frames in a `w`-wide pane; returns its last answer
/// and the pane's left edge.
fn draw<R>(w: f32, mut add: impl FnMut(&mut Ui) -> R) -> (R, f32) {
    let ctx = Context::default();
    let mut out = None;
    for frame in 0..3 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, 600.0))),
            time: Some(f64::from(frame)),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let left = ui.cursor().left();
            out = Some((add(ui), left));
        });
        output.textures_delta.clear();
    }
    out.unwrap_or_else(|| panic!("the frame ran"))
}

/// The left edge of the control column of a two-row `prop_grid`, and the
/// gap from the first row's bottom to the second row's top.
fn grid() -> (f32, f32) {
    let ((left, gap), origin) = draw(800.0, |ui| {
        prop_grid(ui, "form_theme_grid", |ui| {
            ui.label("A");
            let first = ui.button("B").rect;
            ui.end_row();
            ui.label("C");
            let second = ui.button("D").rect;
            ui.end_row();
            (first.left(), second.top() - first.bottom())
        })
    });
    (left - origin, gap)
}

#[test]
fn prop_grid_label_column_follows_the_theme() {
    theme::set_current(&theme::Tokens::DARK);
    let (dark, _) = grid();
    assert!((120.0..140.0).contains(&dark), "the dark column stays at 120: control at {dark}");
    wear(r#""form_label_w": 200"#);
    let (wide, _) = grid();
    theme::set_current(&theme::Tokens::DARK);
    assert!(wide >= 200.0, "a 200 px label column puts the control at {wide}");
}

#[test]
fn prop_grid_row_gap_follows_the_theme() {
    theme::set_current(&theme::Tokens::DARK);
    let (_, dark) = grid();
    assert!((dark - 4.0).abs() < 0.5, "the dark row gap stays 4: {dark}");
    wear(r#""form_grid_gap_y": 12"#);
    let (_, wide) = grid();
    theme::set_current(&theme::Tokens::DARK);
    assert!((wide - 12.0).abs() < 0.5, "a 12 px row gap reads {wide}");
}

/// The left edge of a property row's control column in a 330 px pane.
fn row_control() -> f32 {
    let (left, origin) = draw(330.0, |ui| prop_row(ui, "Depth", |ui| ui.max_rect().left()));
    left - origin
}

#[test]
fn prop_row_label_cell_follows_the_theme() {
    theme::set_current(&theme::Tokens::DARK);
    let dark = row_control();
    assert!(dark < 190.0, "the dark label cell shares the pane: control at {dark}");
    wear(r#""form_label_w": 200"#);
    let wide = row_control();
    wear(r#""form_label_w": 5000"#);
    let hostile = row_control();
    theme::set_current(&theme::Tokens::DARK);
    assert!(wide >= 200.0, "a 200 px label cell puts the control at {wide}");
    assert!(hostile < 330.0 - 48.0, "a hostile label width still leaves the control room: {hostile}");
}

/// The height that an action bar with one destructive action takes.
fn bar_height() -> f32 {
    let (h, _) = draw(400.0, |ui| {
        let top = ui.cursor().top();
        let actions = [Action { label: "Delete", kind: ActionKind::Destructive, enabled: true, hint: None, why_not: None }];
        let _ = action_bar(ui, &actions, &BarInks { danger: egui::Color32::RED });
        ui.cursor().top() - top
    });
    h
}

#[test]
fn action_bar_button_height_follows_the_theme() {
    theme::set_current(&theme::Tokens::DARK);
    let dark = bar_height();
    wear(r#""button_h": 30"#);
    let tall = bar_height();
    theme::set_current(&theme::Tokens::DARK);
    assert!((tall - dark - 6.0).abs() < 0.5, "a 30 px button row is 6 px taller than the 24 px one: {dark} -> {tall}");
}

/// The height that one open group with an empty body takes.
fn group_height() -> f32 {
    let (h, _) = draw(400.0, |ui| {
        let top = ui.cursor().top();
        let _ = group(ui, "Passes", None, |_ui| ());
        ui.cursor().top() - top
    });
    h
}

#[test]
fn group_gap_follows_the_theme() {
    theme::set_current(&theme::Tokens::DARK);
    let dark = group_height();
    wear(r#""form_group_gap": 20"#);
    let wide = group_height();
    theme::set_current(&theme::Tokens::DARK);
    assert!((wide - dark - 14.0).abs() < 0.5, "a 20 px group gap is 14 px more than 6: {dark} -> {wide}");
}
