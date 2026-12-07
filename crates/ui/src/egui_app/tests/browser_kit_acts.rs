//! #5952: the kit Browser's gestures as CamCraft's acts - a section
//! header's fold, a secondary click's menu and where it hangs, and the
//! kit keyboard (arrows, fold keys, Enter, F2) over CamCraft's rows.
//! Gate map: covers ui::egui_app::browser_kit (act, Drawn::anchor).
//! Provenance: our own tests over the SolidCraft kit's Browser.

use std::collections::HashMap;

use solidcraft_ui_kit::browser::BrowserState;

use super::*;
use crate::egui_app::browser_kit::{self, Act, Drawn};
use crate::egui_app::browser_tree::{BrowserSection, Leaf};

type H = Harness<'static, (BrowserState, Vec<Act>)>;

fn row(label: &str, kind: tree_rows::Kind, depth: usize) -> tree_rows::Row {
    tree_rows::Row { label: label.into(), suffix: String::new(), kind, icon: None, state: None, selected: false, hidden: false, depth }
}

/// The rows in the kit Browser, the acts of each pass kept.
fn browser(rows: Vec<tree_rows::Row>, leaves: Vec<Leaf>) -> H {
    let mut h = Harness::builder().with_size(Vec2::new(300.0, 240.0)).build_ui_state(
        move |ui, (state, acts): &mut (BrowserState, Vec<Act>)| {
            let (_, next) = browser_kit::show(ui, state, &rows, &leaves, &HashMap::new(), None);
            acts.extend(next);
        },
        (BrowserState::default(), Vec::new()),
    );
    h.run_steps(3);
    h
}

fn take(h: &mut H) -> Vec<Act> {
    std::mem::take(&mut h.state_mut().1)
}

#[test]
fn a_section_header_click_folds_it() {
    let mut h = browser(vec![row("SETUP", tree_rows::Kind::Parent(true), 0)], vec![Leaf::Parent(BrowserSection::Setup)]);
    h.get_by_label("Browser: SETUP").click();
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(0), Act::Fold(0, false)], "the header clicks and folds (click_folds)");
}

#[test]
fn a_secondary_click_opens_the_row_menu() {
    let mut h = browser(vec![row("Contour1", tree_rows::Kind::Op, 1)], vec![Leaf::Op("Contour1".into())]);
    h.get_by_label("Browser: Contour1").click_secondary();
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Menu(0)], "a secondary click asks for the row's menu, nothing else");
}

/// The menu hangs under its kit row; under the top of the rows when its
/// row is out of view; and waits (no anchor) on a pass with no rows drawn.
#[test]
fn a_row_menu_hangs_under_its_row_or_the_rows() {
    let area = egui::Rect::from_min_size(egui::pos2(10.0, 50.0), Vec2::new(200.0, 300.0));
    let first = egui::Rect::from_min_size(egui::pos2(10.0, 50.0), Vec2::new(200.0, 24.0));
    let drawn = Drawn { rects: vec![Some(first), None], labels: vec![None, None], area };
    assert_eq!(drawn.anchor(0), Some(first), "a row in view: its own rect");
    let top = drawn.anchor(1).expect("a row out of view still anchors");
    assert_eq!((top.min, top.height()), (area.min, 24.0), "the top of the rows, one row high");
    let none = Drawn { rects: vec![None], labels: vec![None], area: egui::Rect::NOTHING };
    assert_eq!(none.anchor(0), None, "no rows drawn this pass: the menu waits");
}

#[test]
fn the_kit_keyboard_walks_folds_and_opens_the_rows() {
    let rows = vec![row("A", tree_rows::Kind::Op, 1), row("B", tree_rows::Kind::Op, 1), row("MODELS", tree_rows::Kind::Parent(false), 0)];
    let leaves = vec![Leaf::Op("A".into()), Leaf::Op("B".into()), Leaf::Parent(BrowserSection::Models)];
    let mut h = browser(rows, leaves);
    h.get_by_label("Browser: A").click();
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(0)], "a click on a row is its click");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(1)], "ArrowDown selects the next row, as a click on it");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(1)], "Enter opens the row, as a click on it");
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(2)]);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Fold(2, true)], "ArrowRight opens a closed section");
    h.key_press(egui::Key::ArrowUp);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(1)], "ArrowUp selects the row above");
}

#[test]
fn f2_on_a_model_group_asks_for_its_rename() {
    let mut h = browser(vec![row("Assembly", tree_rows::Kind::ModelGroup(false), 1)], vec![Leaf::ModelGroup("Assembly".into())]);
    h.get_by_label("Browser: Assembly").click();
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Click(0)]);
    h.key_press(egui::Key::F2);
    h.run_steps(3);
    assert_eq!(take(&mut h), vec![Act::Rename(0)], "F2 asks CamCraft's own name field (Rename::Host)");
}
