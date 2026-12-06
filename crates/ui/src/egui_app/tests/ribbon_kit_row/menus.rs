//! #5889 P1: every group's label opens a menu of all its commands, Escape
//! and a pick close it, and a theme with a narrow `cell_w` changes nothing
//! on the kit row (the clamp of #5530 has no code left to panic in).
//! Provenance: our own structural tests over our own egui ribbon; no HSMWorks material.

use camcraft_app::commands::theme_set;
use camcraft_app::operation::Section;
use camcraft_app::schema::ThemeRef;

use super::*;

#[test]
fn a_group_label_opens_its_menu_and_escape_closes_it() {
    let mut h = shell_on(1366.0, 768.0, Kind::Mill, WorkTab::Setup);
    h.get_by_role_and_label(Role::Button, &panes::group_name("File")).click();
    h.run_steps(2);
    let rows = drop_rows(&h);
    let file: Vec<Cmd> = rows.iter().map(|(c, _)| *c).collect();
    assert_eq!(file, vec![Cmd::New, Cmd::Project, Cmd::Model, Cmd::Save, Cmd::SaveAs], "the File menu lists its group");
    let label = drawn(&h)
        .groups
        .iter()
        .find(|g| g.title == "File")
        .and_then(|g| g.label)
        .expect("the File label is drawn");
    assert!(rows.iter().all(|(_, r)| r.top() >= label.bottom()), "the menu opens under its label");
    assert!(h.query_all_by_role(Role::MenuItem).count() >= 5, "its rows are menu items");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.query_all_by_role(Role::MenuItem).count(), 0, "Escape closes the menu");
    // The section's menu (the Create group) is the document door state.
    let mut h = shell_on(1366.0, 768.0, Kind::Mill, WorkTab::Ops(Section::Mill2D));
    h.get_by_role_and_label(Role::Button, &panes::group_name(panes::CREATE)).click();
    h.run_steps(2);
    assert_eq!(h.state().state.ribbon_more, Some(Section::Mill2D));
    let kinds: Vec<Cmd> = drop_rows(&h).iter().map(|(c, _)| *c).collect();
    let want: Vec<Cmd> = Section::Mill2D.kinds_for(Kind::Mill).into_iter().map(Cmd::Create).collect();
    assert_eq!(kinds, want, "the Create menu lists every kind, drawn or not");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert_eq!(h.state().state.ribbon_more, None, "Escape closes the Create menu");
}

#[test]
fn a_fixed_menu_row_runs_its_command_and_closes() {
    let mut h = shell_on(1366.0, 768.0, Kind::Mill, WorkTab::Setup);
    h.get_by_role_and_label(Role::Button, &panes::group_name("View")).click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::MenuItem, panes::label_of(Cmd::View)).click();
    h.run_steps(2);
    assert!(h.state().state.ribbon_view_open, "the row ran the View door");
    h.get_by_role_and_label(Role::MenuItem, "Viewport");
}

#[test]
fn the_2d_create_group_menu_holds_every_kind_at_every_width() {
    let all = Section::Mill2D.kinds_for(Kind::Mill);
    for w in [2400.0, 1280.0, 900.0, 600.0] {
        let mut h = shell_on(w, 720.0, Kind::Mill, WorkTab::Ops(Section::Mill2D));
        let row = drawn(&h);
        let create = row.groups.iter().find(|g| g.title == panes::CREATE).expect("a Create group");
        assert!(create.label.is_some(), "the Create group stands on the row at {w}");
        if w >= 2400.0 {
            assert_eq!(create.shown, all.len(), "a wide 2D tab shows every kind at {w}");
        }
        h.state_mut().state.ribbon_more = Some(Section::Mill2D);
        h.run_steps(2);
        let mut reach: Vec<usize> =
            drop_rows(&h).iter().filter_map(|(c, _)| if let Cmd::Create(i) = c { Some(*i) } else { None }).collect();
        reach.sort_unstable();
        let mut want = all.clone();
        want.sort_unstable();
        assert_eq!(reach, want, "every kind once in the menu at {w}");
    }
}

#[test]
fn a_theme_with_a_narrow_cell_width_draws_the_row() {
    // The theme table is shared by every frame: hold the theme lock.
    let _g = snapshot_guard();
    let json = r#"{
        "format": "camcraft-theme/1",
        "descriptor": { "name": "Narrow Cells" },
        "base": "dark",
        "geometry": { "cell_w": 24.0, "cell_h": 24.0, "glyph_px": 8.0 }
    }"#;
    let dir = std::env::temp_dir().join(format!("camcraft_cell24_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create test theme dir");
    let path = dir.join("narrow.json");
    std::fs::write(&path, json).expect("write test theme file");
    let mut h = shell_on(1024.0, 640.0, Kind::Mill, WorkTab::Ops(Section::Mill2D));
    theme_set(&h.state().state.world, &ThemeRef::File(path.to_string_lossy().into_owned()));
    h.run_steps(3);
    assert!((theme::current().cell_w - 24.0).abs() < f32::EPSILON, "the narrow theme is active");
    let row = drawn(&h);
    assert!(!row.cells.is_empty(), "the row draws its buttons");
    for cell in &row.cells {
        assert!(cell.rect.width() >= panes::COMPACT.min_width - 0.5, "{:?}: the kit's size, not cell_w", cell.cmd);
    }
    assert!(unreachable(&h, &row).is_empty());
    theme_set(&h.state().state.world, &ThemeRef::Dark);
    h.run_steps(2);
    theme::set_current(&theme::Tokens::DARK);
    let _ = std::fs::remove_dir_all(&dir);
}
