//! The machine editor's overview (#745, #5960): the `Machine::rows` facts
//! as label | value rows in the SolidCraft kit's table (`table_custom`),
//! compact and headless. A value too long for its cell is cut by the kit,
//! which shows the whole value on hover; rows do not grow. The rows are
//! read-only and have no command. The setup's Machine page keeps the
//! `egui::Grid` of `machine_grid.rs`: its rows would take the kit's
//! compact row height (28 points) and push its buttons below a 720 px
//! window.
//!
//! Provenance: our own layout over the SolidCraft kit's table; no HSMWorks
//! material involved.

use camcraft_app::machine::Machine;
use camcraft_app::units::Unit;
use egui::Ui;
use solidcraft_ui_kit::{Column, Text, table_custom};

use super::kit_table::{Face, cell_width, revealed};

/// The column names, for automation (the table shows no head).
const LABEL: &str = "Property";
const VALUE: &str = "Value";

/// Draw `m` as label | value rows.
pub(super) fn machine_table(ui: &mut Ui, id: &str, m: &Machine, unit: Unit) {
    let rows = m.rows(unit);
    let label_w = cell_width(ui, rows.iter().map(|(k, _)| *k), Face::Cell);
    let columns = [Column::new(LABEL, 0.0).min_content_width(label_w), Column::new(VALUE, 1.0).flex().min_content_width(60.0)];
    table_custom(ui, id, &columns, "", |ui, table| {
        table.compact();
        for (label, value) in &rows {
            let mut reveal = false;
            // The row is named by label and value, so the label's own
            // cell is the one node that carries the label alone.
            let key = format!("{label} {value}");
            let row = table.row(ui, &key, false, |row| {
                row.cell(|ui| revealed(ui, &mut reveal, |ui| solidcraft_ui_kit::text(ui, label, Text::Cell)));
                row.cell(|ui| solidcraft_ui_kit::text(ui, value, Text::Cell));
            });
            if reveal || row.gained_focus() {
                table.reveal_row(row.rect);
            }
        }
    });
}
