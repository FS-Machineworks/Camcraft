//! #5960: the column sort of the tool library list, on the SolidCraft kit's
//! `sort_header` and `Sort` (a click steps A to Z, Z to A, then back to
//! the listed order). The order is view state kept in egui memory: it
//! queues no command and changes no tool.
//! Provenance: our own ordering over the list rows; the header control is
//! the SolidCraft kit's. No HSMWorks material involved.

use std::cmp::Ordering;

use egui::Ui;
use solidcraft_ui_kit::{Sort, natural_cmp, sort_header};

use crate::egui_app::browser_tree::kind_name;
use crate::state::ToolRow;

/// The columns whose head sorts the rows: T to Recipes (not the drawing
/// and not the mark).
const SORTED: std::ops::RangeInclusive<usize> = 1..=9;

/// The sorted column and its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Order {
    pub(crate) column: usize,
    pub(crate) sort: Sort,
}

fn key() -> egui::Id {
    egui::Id::unique("tool_library_sort")
}

/// The order the list is drawn in now.
pub(crate) fn current(ctx: &egui::Context) -> Order {
    ctx.data(|d| d.get_temp(key())).unwrap_or_default()
}

/// Draw the head of `column` as a sort control; false leaves the plain
/// kit heading (the drawing and the mark).
pub(super) fn header(ui: &mut Ui, column: usize, label: &str) -> bool {
    if !SORTED.contains(&column) {
        return false;
    }
    let order = current(ui.ctx());
    let mut sort = if order.column == column { order.sort } else { Sort::Listed };
    let before = sort;
    sort_header(ui, label, &mut sort);
    if sort != before {
        ui.ctx().data_mut(|d| d.insert_temp(key(), Order { column, sort }));
    }
    true
}

/// What a row is sorted by in one column.
enum Key<'a> {
    Text(&'a str),
    Number(Option<f64>),
}

fn key_of(r: &ToolRow, column: usize) -> Key<'_> {
    let t = &r.tool;
    match column {
        1 => Key::Number(r.number.map(f64::from)),
        3 => Key::Text(kind_name(t.kind)),
        4 => Key::Number(Some(t.diameter)),
        5 => Key::Number(Some(t.flute_len)),
        6 => Key::Number(t.flutes.map(f64::from)),
        7 => Key::Text(r.holder.as_deref().unwrap_or("")),
        8 => Key::Number(r.gauge),
        // A count of rows stays far inside f64's exact integers.
        9 => Key::Number(Some(t.cutting.len() as f64)),
        _ => Key::Text(&r.name),
    }
}

/// Two numbers in ascending order; a row without the number goes last.
fn numbers(a: Option<f64>, b: Option<f64>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
    }
}

fn ascending(a: &ToolRow, b: &ToolRow, column: usize) -> Ordering {
    match (key_of(a, column), key_of(b, column)) {
        (Key::Number(x), Key::Number(y)) => numbers(x, y),
        (Key::Text(x), Key::Text(y)) => natural_cmp(x, y),
        _ => Ordering::Equal,
    }
    // Equal keys keep a fixed order: by name.
    .then_with(|| natural_cmp(&a.name, &b.name))
}

/// Put `rows` in `order`; `Sort::Listed` leaves them as listed.
pub(super) fn apply(rows: &mut [&ToolRow], order: Order) {
    match order.sort {
        Sort::Listed => {}
        Sort::Ascending => rows.sort_by(|a, b| ascending(a, b, order.column)),
        Sort::Descending => rows.sort_by(|a, b| ascending(b, a, order.column)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_sort_by_value_and_a_missing_number_goes_last() {
        assert_eq!(numbers(Some(2.0), Some(10.0)), Ordering::Less);
        assert_eq!(numbers(Some(6.5), Some(6.25)), Ordering::Greater);
        assert_eq!(numbers(None, Some(1.0)), Ordering::Greater);
        assert_eq!(numbers(Some(1.0), None), Ordering::Less);
        assert_eq!(numbers(None, None), Ordering::Equal);
    }
}
