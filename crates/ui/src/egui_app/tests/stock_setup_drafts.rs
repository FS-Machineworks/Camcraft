//! #9717: a number that was typed on the Stock page of one setup is not on the
//! page of the next setup, and the next "Around the model" does not use it.
//! Gate map: covers ui::state::state_stock_pose, ui::egui_app::stock_page,
//! ui::egui_app::stock_quick_op.
//! Provenance: our own page law over the real shell.

use super::*;
use crate::egui_app::tests::untouched_fields::type_digits;
use camcraft_app::geometry::{Point3, cube};
use camcraft_app::stock::StockShape;
use camcraft_app::{model, setup};
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

type H = Harness<'static, ShellUi>;

const TYPED: &str = "43.5";

fn send(h: &mut H, kind: CommandKind) {
    h.state_mut().state.pending.push_back(kind);
    h.run_steps(4);
}

fn activate(h: &mut H, name: &str) {
    send(h, CommandKind::ActivateSetup(Some(name.into())));
    assert_eq!(setup::active(&h.state().state.world).as_deref(), Some(name));
}

/// A 40 x 40 x 20 part and two setups on the Stock page: Setup1 is active and
/// has the proposed block, Setup2 has no stock.
fn two_setups() -> H {
    let mut h = Harness::builder().with_size(Vec2::new(1366.0, 1600.0)).build_ui_state(frame, ShellUi::fresh());
    h.state_mut().state.ui_target = UiTarget::Stock;
    h.run_steps(3);
    let mesh = cube(Point3::ZERO, Point3::new(40.0, 40.0, 20.0));
    h.state_mut().state.land_import_for_test("part.stl".into(), camcraft_app::commands::ImportModel::from_mesh("part", mesh));
    h.run_steps(4);
    send(&mut h, CommandKind::AddSetup { carry: false });
    activate(&mut h, "Setup1");
    assert!(stock(&h, "Setup1").is_some() && stock(&h, "Setup2").is_none());
    h
}

fn stock(h: &H, name: &str) -> Option<StockShape> {
    let w = &h.state().state.world;
    model::stock_def_of(w, &setup::stock_entity(w, Some(name))?)
}

/// The number that the field `label` shows.
#[track_caller]
fn shown(h: &H, label: &str) -> f64 {
    let text = h.get_by_role_and_label(Role::SpinButton, label).accesskit_node().value().unwrap_or_default().to_owned();
    let number = text.split_whitespace().next().and_then(|t| t.parse().ok());
    number.unwrap_or_else(|| panic!("{label} shows a number: {text:?}"))
}

#[test]
fn a_typed_add_sides_stays_in_its_setup() {
    let mut h = two_setups();
    type_digits(&mut h, "Add sides", 0, TYPED);
    assert_eq!(stock(&h, "Setup1"), Some(StockShape::Box { dx: 127.0, dy: 127.0, dz: 24.0 }));
    activate(&mut h, "Setup2");
    assert_eq!(shown(&h, "Add sides"), 2.0, "nobody typed a number for setup 2");
    activate(&mut h, "Setup1");
    assert_eq!(shown(&h, "Add sides"), 43.5, "setup 1 reads its own stock");
}

/// The block of Setup2 cuts into the part, so it has no room of its own.
#[test]
fn around_the_model_in_setup_2_uses_no_room_of_setup_1() {
    let mut h = two_setups();
    activate(&mut h, "Setup2");
    let small = StockShape::Box { dx: 10.0, dy: 10.0, dz: 10.0 };
    send(&mut h, CommandKind::SetStock { shape: small.clone(), pos: [0.0; 3], yaw_deg: 0.0 });
    activate(&mut h, "Setup1");
    type_digits(&mut h, "Add sides", 0, TYPED);
    activate(&mut h, "Setup2");
    assert_eq!(stock(&h, "Setup2"), Some(small), "the switch changes no stock");
    h.pick_choice("Size", "Around the model");
    assert_eq!(stock(&h, "Setup2"), Some(StockShape::Box { dx: 44.0, dy: 44.0, dz: 24.0 }), "2 mm on each side");
}

#[test]
fn a_typed_add_all_round_stays_in_its_setup() {
    let mut h = two_setups();
    h.pick_choice("Stock shape", "Cylinder");
    type_digits(&mut h, "Add all round", 0, TYPED);
    let Some(StockShape::Cylinder { height, .. }) = stock(&h, "Setup1") else { panic!("setup 1 has a cylinder") };
    assert_eq!(height, 107.0, "43.5 mm above and below the part");
    activate(&mut h, "Setup2");
    h.pick_choice("Stock shape", "Cylinder");
    let Some(StockShape::Cylinder { height, .. }) = stock(&h, "Setup2") else { panic!("setup 2 has a cylinder") };
    assert_eq!(height, 24.0, "2 mm above and below the part");
}

#[test]
fn a_typed_quick_op_depth_stays_in_its_setup() {
    let mut h = two_setups();
    type_digits(&mut h, "Depth", 0, TYPED);
    assert_eq!(shown(&h, "Depth"), 43.5);
    activate(&mut h, "Setup2");
    assert_eq!(shown(&h, "Depth"), 1.0, "nobody typed a depth for setup 2");
    activate(&mut h, "Setup1");
    assert_eq!(shown(&h, "Depth"), 43.5, "the draft of setup 1 is kept");
}

/// A control, the same before and after #9717: one setup that goes from four
/// different sides to a cylinder folds them to the one that the page shows.
#[test]
fn four_sides_fold_when_the_same_setup_loses_its_box() {
    let mut h = two_setups();
    send(&mut h, CommandKind::StockFitSides { sides: [1.0, 3.0, 0.0, 2.0, 0.5, 4.0] });
    h.get_by_label("Each side on its own").click();
    h.run_steps(3);
    h.pick_choice("Stock shape", "Cylinder");
    assert_eq!(h.state().state.stock_ui.fit_sides, [1.0, 1.0, 1.0, 1.0, 0.5, 4.0]);
    h.pick_choice("Stock shape", "Box");
    assert_eq!(stock(&h, "Setup1"), Some(StockShape::Box { dx: 42.0, dy: 42.0, dz: 24.5 }));
}
