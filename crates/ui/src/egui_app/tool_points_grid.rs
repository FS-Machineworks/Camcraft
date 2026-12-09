//! #5960: the point rows of the tool shape editor's two drawn outlines -
//! the holder profile (#2397) and the cutter (#93) - on the SolidCraft kit
//! `Grid`. A row is one outline point: its number, its height, radius and
//! arc radius (number cells in the unit in use), a "+" that inserts a
//! point after it and a remove button. One grid gesture (a commit, a
//! paste, a fill) comes back as one list of edits that changes the draft
//! as one whole; Apply profile and Apply cutter stay the one command each.
//! Text that is not a finite length is refused by the cell's name before
//! it reaches the draft (Prime Directive: refuse early and by name); the
//! outline checks (`holder_check`, `cutter_profile::check`) still refuse a
//! degenerate outline after it. The range is main's: any finite length.
//! Provenance: our own glue over the SolidCraft kit's grid; no HSMWorks
//! material involved.

use std::borrow::Cow;

use egui::{Color32, Context, Id, Ui};
use solidcraft_ui_kit::{CellKind, Edit, Grid, GridColumn, GridSource, RowRef, bin_button};

use camcraft_app::spun::SpunPoint;
use camcraft_app::units::{self, Unit};

/// The grid ids: their cells publish `grid:{id}:{row}:{column}`.
pub(crate) const PROFILE: &str = "tool_profile_points";
pub(crate) const CUTTER: &str = "tool_cutter_points";
const HEIGHT: usize = 1;
const RADIUS: usize = 2;
const ARC: usize = 3;
/// The row's buttons: its remove button and its "+".
const ACTIONS: usize = 4;

/// The table's width: about the side view's below it (`tool_profile_page`).
const WIDTH: f32 = 280.0;
/// The point number column: two digits and the cell's insets.
const NUMBER_W: f32 = 28.0;

/// The column headings of the three value columns.
pub(crate) const HEIGHT_HEAD: &str = "Height";
pub(crate) const RADIUS_HEAD: &str = "Radius";
pub(crate) const ARC_HEAD: &str = "Arc";

/// The grid's view state.
pub(crate) fn state(id: &str) -> Id {
    Id::NULL.with(("tool_points_grid", id))
}

fn refusal_key(id: &str) -> Id {
    Id::NULL.with(("tool_points_refused", id))
}

/// The row of point `k` (from 1): its key and the name of its row.
pub(crate) fn row_key(k: usize) -> String {
    format!("Point {k}")
}

/// The accessible name of point `k`'s insert button.
pub(crate) fn insert_label(k: usize) -> String {
    format!("Insert a point after point {k}")
}

/// The accessible name of point `k`'s remove button.
pub(crate) fn remove_label(k: usize) -> String {
    format!("Remove point {k}")
}

/// A length as a cell shows it, in the unit in use: up to three decimals
/// in mm, four in inches. The unit stands in the note over the table:
/// the cells are narrow, and the kit draws them in a monospace face.
fn shown(v: f64, u: Unit) -> String {
    let places = if u == Unit::Millimeters { 3 } else { 4 };
    let s = format!("{:.*}", places, units::to_display(v, u));
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let s = if s == "-0" { "0" } else { s };
    s.to_owned()
}

/// The length (mm) typed into the `what` cell of point `k`, or why it is
/// refused.
fn parse(k: usize, what: &str, text: &str, u: Unit) -> Result<f64, String> {
    let unit = u.suffix();
    let t = text.trim();
    let t = t.strip_suffix(unit).unwrap_or(t).trim();
    if t.is_empty() {
        return Err(format!("Point {k} {what} needs a value in {unit}"));
    }
    let d: f64 = t.parse().map_err(|_| format!("Point {k} {what}: \"{}\" is not a length in {unit}", text.trim()))?;
    let v = units::from_display(d, u);
    if !d.is_finite() || !v.is_finite() {
        return Err(format!("Point {k} {what} must be a finite length in {unit}, not {}", text.trim()));
    }
    Ok(v)
}

/// The draft's points as grid rows. It only reads them; a press of a
/// row button is noted for the caller.
struct Points<'a> {
    pts: &'a [SpunPoint],
    u: Unit,
    editable: bool,
    ctl: f32,
    insert: Option<usize>,
    remove: Option<usize>,
}

impl GridSource for Points<'_> {
    fn columns(&self) -> Vec<GridColumn> {
        let value = |key: &str, head: &str| {
            if self.editable {
                GridColumn::new(key, head, 2.0, CellKind::Number { unit: self.u.suffix().to_owned() }).flex().edit_on_click()
            } else {
                GridColumn::new(key, head, 2.0, CellKind::ReadOnly).flex()
            }
        };
        vec![
            GridColumn::new("point", "#", 0.0, CellKind::ReadOnly).min_content_width(NUMBER_W),
            value("height", HEIGHT_HEAD),
            value("radius", RADIUS_HEAD),
            value("arc", ARC_HEAD),
            GridColumn::new("actions", "Remove or insert", 0.0, CellKind::Custom).icon_only().min_content_width(self.ctl * 2.0),
        ]
    }

    fn row_count(&self) -> usize {
        self.pts.len()
    }

    fn row_key(&self, row: usize) -> Cow<'_, str> {
        Cow::Owned(row_key(row + 1))
    }

    fn text(&self, row: usize, col: usize) -> Cow<'_, str> {
        let Some(p) = self.pts.get(row) else {
            return Cow::Borrowed("");
        };
        match col {
            0 => Cow::Owned((row + 1).to_string()),
            HEIGHT => Cow::Owned(shown(p.z, self.u)),
            RADIUS => Cow::Owned(shown(p.r, self.u)),
            ARC => Cow::Owned(shown(p.arc, self.u)),
            _ => Cow::Borrowed(""),
        }
    }

    fn set_cell(&mut self, row: usize, col: usize, text: &str) -> Result<(), String> {
        let k = row + 1;
        match col {
            _ if !self.editable => Err(format!("Point {k} changes in Custom only")),
            HEIGHT => parse(k, "height", text, self.u).map(|_| ()),
            RADIUS => parse(k, "radius", text, self.u).map(|_| ()),
            ARC => parse(k, "arc", text, self.u).map(|_| ()),
            _ => Err(format!("Point {k} cannot change here")),
        }
    }

    fn draw(&mut self, ui: &mut Ui, row: usize, col: usize) -> Option<egui::Response> {
        if col != ACTIONS {
            return None;
        }
        // Parametric shows the buttons greyed, as before (#2007). The bin
        // stands first, so the rows' bins line up: the last point has no
        // "+" (a new point goes between two).
        let on = self.editable;
        let last = row + 1 >= self.pts.len();
        let r = ui.add_enabled_ui(on, |ui| {
            ui.horizontal(|ui| {
                let bin = bin_button(ui, &remove_label(row + 1));
                // The kit's "plus" glyph is not in this app's icon set: a
                // plain "+" button, named for its row (as before, #2007).
                let plus = (!last).then(|| {
                    let label = insert_label(row + 1);
                    let r = ui.add(egui::Button::new("+").small()).on_hover_text(&label);
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &label));
                    r
                });
                (bin, plus)
            })
            .inner
        });
        let (bin, plus) = r.inner;
        if on && bin.clicked() {
            self.remove = Some(row);
        }
        if on && plus.as_ref().is_some_and(egui::Response::clicked) {
            self.insert = Some(row);
        }
        Some(plus.map_or(bin.clone(), |p| bin | p))
    }
}

/// Apply one gesture's edits to the points, all or none: the first
/// refusal names the cell and nothing changes. Text that reads as the
/// value the cell shows keeps the exact value (a commit that changed
/// nothing does not round the point).
fn apply(pts: &mut [SpunPoint], edits: &[Edit], u: Unit) -> Result<(), String> {
    let mut next = pts.to_vec();
    for e in edits {
        let RowRef::Existing(key) = e.row() else {
            return Err("the outline takes new points from the \"+\" of a row only".to_owned());
        };
        let Some(i) = (1..=next.len()).find(|k| row_key(*k) == *key).map(|k| k - 1) else {
            return Err(format!("{key} is gone"));
        };
        let p = &mut next[i];
        let (what, cur) = match e.col() {
            HEIGHT => ("height", &mut p.z),
            RADIUS => ("radius", &mut p.r),
            ARC => ("arc", &mut p.arc),
            _ => return Err(format!("{key} cannot change here")),
        };
        let v = parse(i + 1, what, e.text(), u)?;
        if parse(i + 1, what, &shown(*cur, u), u) != Ok(v) {
            *cur = v;
        }
    }
    pts.copy_from_slice(&next);
    Ok(())
}

/// The last refusal of grid `id`, shown over the grid until the next
/// accepted edit, an Escape, or a press of "+" or a remove button.
pub(crate) fn refused(ctx: &Context, id: &str) -> Option<String> {
    ctx.data(|d| d.get_temp::<String>(refusal_key(id)))
}

/// Forget grid `id`'s view state and refusal (a point comes or goes).
pub(crate) fn forget(ctx: &Context, id: &str) {
    Grid::forget(ctx, state(id));
    ctx.data_mut(|d| d.remove::<String>(refusal_key(id)));
}

/// Draw `pts` as grid `id` and apply what the user did to them (the
/// draft; no command). Read-only unless `editable` (Custom). Returns the
/// row to insert after and the row to remove, when pressed.
pub(crate) fn show(ui: &mut Ui, id: &str, pts: &mut [SpunPoint], u: Unit, editable: bool, ink: Color32) -> (Option<usize>, Option<usize>) {
    let ctx = ui.ctx().clone();
    // Parametric draws the outline from the numbers: an edit left open in
    // Custom, or its refusal, does not stay.
    if !editable && (refused(&ctx, id).is_some() || Grid::editing(&ctx, state(id)).is_some()) {
        forget(&ctx, id);
    }
    let ctl = ui.spacing().interact_size.y + ui.spacing().item_spacing.x * 2.0;
    let mut src = Points { pts: &*pts, u, editable, ctl, insert: None, remove: None };
    // The view column of the shape window has the side view's width; the
    // kit table fills the width it is given, so it gets that width (the
    // column itself has none left over). #2007: every row stays in view;
    // the page scrolls, not the table (the kit rows are taller).
    let out = ui
        .allocate_ui(egui::vec2(WIDTH, 0.0), |ui| {
            let note = format!("in {}: height from the tip, radius from the axis; arc 0 is a line", u.suffix());
            ui.add(egui::Label::new(egui::RichText::new(note).weak()).wrap());
            if let Some(why) = refused(&ctx, id) {
                super::super::error_text::error_text(ui, ink, &why);
            }
            Grid::new(id).state(state(id)).compact().show(ui, &mut src)
        })
        .inner;
    let (insert, remove) = (src.insert, src.remove);
    if let Some(why) = out.refused {
        ctx.data_mut(|d| d.insert_temp(refusal_key(id), why));
    }
    if out.cancelled.is_some() {
        ctx.data_mut(|d| d.remove::<String>(refusal_key(id)));
    }
    if editable && !out.edits.is_empty() {
        match apply(pts, &out.edits, u) {
            Ok(()) => ctx.data_mut(|d| d.remove::<String>(refusal_key(id))),
            Err(why) => {
                Grid::refuse(&ctx, state(id), &why);
                ctx.data_mut(|d| d.insert_temp(refusal_key(id), why));
            }
        }
    }
    if insert.is_some() || remove.is_some() {
        forget(&ctx, id);
    }
    (insert, remove)
}

/// Before Apply: land a value still being typed in grid `id`, as Enter
/// would, or say why it is refused; a refusal not put right yet refuses
/// too, by the cell's name.
pub(crate) fn settle(ctx: &Context, id: &str, pts: &mut [SpunPoint], u: Unit) -> Result<(), String> {
    if let Some((row, col, text)) = Grid::editing(ctx, state(id)) {
        apply(pts, &[Edit::Set { row: RowRef::Existing(row), col, text }], u)?;
        forget(ctx, id);
    }
    refused(ctx, id).map_or(Ok(()), Err)
}

/// Open point `k`'s `col` cell (1 height, 2 radius, 3 arc) of grid `id`
/// for typing, its text all selected (tests: a user's double-click).
#[cfg(test)]
pub(crate) fn open_cell(ctx: &Context, id: &str, k: usize, col: usize, text: String) {
    Grid::edit(ctx, state(id), &row_key(k), k.saturating_sub(1), col, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    const MM: Unit = Unit::Millimeters;

    #[test]
    fn a_length_reads_with_or_without_its_unit_and_bad_text_is_refused_by_name() {
        assert_eq!(parse(2, "height", "12.5 mm", MM), Ok(12.5));
        assert_eq!(parse(2, "height", " -7 ", MM), Ok(-7.0), "main's range: any finite length");
        assert_eq!(shown(12.5, MM), "12.5");
        assert_eq!(shown(-0.0001, MM), "0");
        // The edges of main's range (`UNBOUNDED`, finite): the largest
        // finite lengths land, one step past them is refused by name.
        assert_eq!(parse(2, "arc", "1.7976931348623157e308", MM), Ok(f64::MAX));
        assert_eq!(parse(2, "arc", "-1.7976931348623157e308", MM), Ok(f64::MIN));
        for bad in ["abc", "", " mm", "1e309", "-1e309", "NaN", "inf", "-inf", "1,5"] {
            let e = parse(2, "radius", bad, MM).err().unwrap_or_default();
            assert!(e.starts_with("Point 2 radius"), "{bad:?} -> {e:?}");
        }
    }

    #[test]
    fn an_inch_length_lands_in_mm_and_one_past_the_largest_is_refused() {
        let inch = Unit::Inches;
        assert_eq!(parse(1, "height", "1 in", inch), Ok(25.4));
        assert_eq!(shown(25.4, inch), "1");
        let e = parse(1, "height", "1e307", inch).err().unwrap_or_default();
        assert!(e.starts_with("Point 1 height must be a finite length in in"), "{e}");
    }

    fn set(k: usize, col: usize, text: &str) -> Edit {
        Edit::Set { row: RowRef::Existing(row_key(k)), col, text: text.to_owned() }
    }

    #[test]
    fn one_gesture_lands_whole_or_not_at_all() {
        let mut pts = vec![SpunPoint::line(0.0, 0.0), SpunPoint::line(0.0, 10.0), SpunPoint::line(40.0, 10.0)];
        let before = pts.clone();
        let e = apply(&mut pts, &[set(2, RADIUS, "12"), set(3, ARC, "x")], MM).err().unwrap_or_default();
        assert!(e.starts_with("Point 3 arc"), "{e}");
        assert_eq!(pts, before, "a refused paste changes nothing");
        assert_eq!(apply(&mut pts, &[set(2, RADIUS, "12 mm"), set(3, HEIGHT, "45"), set(3, ARC, "5")], MM), Ok(()));
        assert_eq!((pts[1].r, pts[2].z, pts[2].arc), (12.0, 45.0, 5.0));
        let new = Edit::Set { row: RowRef::New(0), col: HEIGHT, text: "1".into() };
        assert!(apply(&mut pts, &[new], MM).is_err(), "a paste below the last point adds none");
        assert_eq!(apply(&mut pts, &[set(9, HEIGHT, "1")], MM).err().unwrap_or_default(), "Point 9 is gone");
        assert_eq!(apply(&mut pts, &[set(2, ACTIONS, "1")], MM).err().unwrap_or_default(), "Point 2 cannot change here");
    }

    #[test]
    fn a_commit_of_the_shown_text_keeps_the_exact_value() {
        let mut pts = vec![SpunPoint::line(1.234_567, 2.0)];
        assert_eq!(apply(&mut pts, &[set(1, HEIGHT, "1.235 mm"), set(1, HEIGHT, "1.235")], MM), Ok(()));
        assert_eq!(pts[0].z, 1.234_567, "no rounding by a commit that changed nothing");
        assert_eq!(apply(&mut pts, &[set(1, HEIGHT, "1.236")], MM), Ok(()));
        assert_eq!(pts[0].z, 1.236);
    }

    #[test]
    fn parametric_rows_are_read_only() {
        let pts = vec![SpunPoint::line(0.0, 0.0), SpunPoint::line(5.0, 3.0)];
        let mut src = Points { pts: &pts, u: MM, editable: false, ctl: 0.0, insert: None, remove: None };
        assert_eq!(src.set_cell(1, HEIGHT, "1").err().unwrap_or_default(), "Point 2 changes in Custom only");
        let mut src = Points { editable: true, ..src };
        assert_eq!(src.set_cell(1, HEIGHT, "1"), Ok(()));
        assert!(src.set_cell(1, 0, "1").is_err() && src.set_cell(1, ACTIONS, "1").is_err());
    }
}
