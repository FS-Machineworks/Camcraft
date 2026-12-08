//! #5957: the ribbon's Theme door on the kit's menu popup keeps the keys of
//! the list it replaced: Escape closes it, Home and End move to the first
//! and the last row, Enter picks. The list has no type-ahead (the kit's
//! menu has none, and the list it replaced had none).
//! Provenance: our own tests over our own shell; no vendor material.

use super::*;
use camcraft_app::commands::{color_vision_of, theme_of};
use camcraft_app::schema::ThemeRef;
use camcraft_app::schema::ColorVision;
use egui::accesskit::Role;

fn open_door(h: &mut Harness<'static, ShellUi>) {
    h.run();
    h.get_by_role_and_label(Role::Button, "Theme").click();
    assert!(
        super::menu_acts::run_until(h, |h| h.query_by_role_and_label(Role::CheckBox, "Tritanopia").is_some()),
        "the list opens"
    );
}

#[test]
fn escape_closes_the_door_and_changes_nothing() {
    let mut h = shell_harness();
    open_door(&mut h);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().state.ribbon_theme_open, "Escape closes the list");
    assert_eq!(color_vision_of(&h.state().state.world), ColorVision::Off);
}

#[test]
fn end_and_enter_pick_the_last_row() {
    let mut h = shell_harness();
    open_door(&mut h);
    h.key_press(egui::Key::End);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().state.ribbon_theme_open, "a pick closes the list");
    assert_eq!(color_vision_of(&h.state().state.world), ColorVision::Tritan, "End then Enter picks the last mode");
}

#[test]
fn home_and_enter_pick_the_first_row_and_keep_the_current_theme() {
    let mut h = shell_harness();
    open_door(&mut h);
    h.key_press(egui::Key::Home);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().state.ribbon_theme_open, "the current theme's row is a choice too: it closes the list");
    assert_eq!(theme_of(&h.state().state.world), ThemeRef::Dark);
}
