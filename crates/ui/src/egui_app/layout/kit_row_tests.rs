//! #5962 slice 1: the seam's rows on the kit row keep their label column,
//! their names, a hint given after the row, and a tall control.
//! Provenance: our own tests over the seam's kit row adapter.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

use crate::egui_app::test_harness::Harness;

/// The label column comes from the kit's `form_label_width` token: half
/// the row, never under the kit's widest column, and never so wide that
/// the control loses its room.
#[test]
fn label_column_follows_the_kit_token_and_keeps_the_control_room() {
    let floor = solidcraft_theme::Tokens::get().form_label_width * 1.6;
    assert_eq!(super::label_floor(), floor);
    assert_eq!(super::label_width(600.0, 96.0), 300.0, "a wide pane gives half the row");
    assert_eq!(super::label_width(floor * 1.5, 0.0), floor, "a narrow pane keeps the kit's widest column");
    let narrow = super::label_width(200.0, 96.0);
    assert!(narrow + super::label_gap() + 96.0 <= 200.0 + 1e-3, "the control keeps its room: {narrow}");
}

#[derive(Default)]
struct Names {
    on: bool,
    text: String,
}

/// The decision of #5962: a control in a kit row has ONE accessible name,
/// the `labelled_by` relation to the row's label node, as the seam's rows
/// named their controls before. The copy of the row's text that the kit's
/// own check box takes, and the one `name_by_row` gives a native text
/// field, is cleared, so a query by the name finds the control alone.
#[test]
fn a_row_names_its_kit_and_native_controls_once() {
    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 160.0)).build_ui_state(
        |ui, n: &mut Names| {
            super::super::check_row(ui, "Flood coolant", &mut n.on);
            super::super::text_row(ui, "Vendor", &mut n.text, "kit_row_vendor", 120.0);
        },
        Names::default(),
    );
    h.run();
    for (role, name) in [(Role::CheckBox, "Flood coolant"), (Role::TextInput, "Vendor")] {
        let named: Vec<_> = h
            .root()
            .children_recursive()
            .filter(|n| n.accesskit_node().role() == role)
            .map(|n| (n.accesskit_node().label(), n.accesskit_node().labelled_by().count()))
            .collect();
        assert_eq!(named, vec![(Some(name.to_owned()), 1)], "{role:?} {name}");
        assert_eq!(h.get_by_label(name).accesskit_node().role(), role, "a query by the name finds the control");
    }
    h.get_by_role_and_label(Role::Label, "Flood coolant").click();
    h.run();
    assert!(h.state().on, "the caption still toggles the box");
}

/// A `hint` given after its row becomes the row label's hover text (and
/// its description), and the rows' memory forgets a row that is gone.
#[test]
fn a_hint_after_a_row_reaches_the_label_and_the_memory_prunes() {
    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 120.0)).build_ui_state(
        |ui, shown: &mut bool| {
            super::super::prop_row(ui, "Spindle", |ui| ui.label("S1"));
            if *shown {
                super::super::prop_row(ui, "Feed per tooth", |ui| ui.label("0.05"));
                super::super::hint(ui, "The chip each flute takes.");
            }
        },
        true,
    );
    h.run();
    h.run_steps(2);
    let label = h.get_by_role_and_label(Role::Label, "Feed per tooth");
    assert_eq!(label.accesskit_node().description().as_deref(), Some("The chip each flute takes."));
    assert_eq!(super::book_len(&h.ctx), 1);
    let first = super::book_hints(&h.ctx);
    h.run_steps(3);
    let later = super::book_hints(&h.ctx);
    assert!(first.len() == 1 && later.len() == 1 && std::sync::Arc::ptr_eq(&first[0], &later[0]), "an unchanged hint is not copied each frame");
    *h.state_mut() = false;
    h.run_steps(3);
    assert_eq!(super::book_len(&h.ctx), 0, "a row no longer drawn leaves the memory");
}

/// A control taller than one line (the tool's notes field) gets a row
/// that holds it: the kit row would clip it to one line.
#[test]
fn a_tall_control_gets_a_row_that_holds_it() {
    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 240.0)).build_ui_state(
        |ui, text: &mut String| {
            super::super::prop_row(ui, "Notes", |ui| {
                let r = ui.add(egui::TextEdit::multiline(text).id_salt("kit_row_notes").desired_rows(4));
                super::super::name_by_row(ui, r)
            });
            ui.label("After the notes");
        },
        "one\ntwo\nthree\nfour".to_owned(),
    );
    h.run();
    let notes = h.get_by(|n| n.role() != Role::Label && n.label().as_deref() == Some("Notes")).rect();
    let after = h.get_by_role_and_label(Role::Label, "After the notes").rect();
    assert!(notes.height() > solidcraft_ui_kit::row_height(), "the field is taller than one row: {notes:?}");
    assert!(after.top() >= notes.bottom() - 0.5, "the next line starts under the whole field: {notes:?} {after:?}");
}
