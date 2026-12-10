//! #5962 slice 2: every tab of every operation page draws its fields last
//! in their rows, so each field fills the rest of the control column and
//! no row is kept at the old width (a row with controls after a field is
//! clipped on its first frame).
//! Gate map: covers ui::egui_app::layout::kit_fill and the operation pages.
//! Provenance: our own test over the seam's kit row adapter.

use super::*;

#[test]
fn no_operation_page_row_has_controls_after_a_field() {
    let mut harness = shell_harness();
    harness.run();
    let secs = super::super::op_tabs::SECTIONS;
    let mut bad: Vec<String> = Vec::new();
    let mut tabs = 0;
    for (ki, k) in camcraft_app::operation::KindInfo::ALL.iter().enumerate() {
        let cur = harness.state().state.op_ui.params.clone();
        let retyped = crate::operations::retype(&cur, ki);
        let kind = retyped.kind();
        harness.state_mut().state.op_ui.params = retyped;
        for (si, sname) in secs.iter().enumerate() {
            if !super::super::op_tabs::has_section(kind, si) {
                continue;
            }
            harness.state_mut().state.op_tab = si;
            harness.run();
            tabs += 1;
            let kept = super::super::layout::fill_book_len(&harness.ctx);
            if kept > 0 {
                bad.push(format!("{} / {sname}: {kept} row(s)", k.label));
            }
        }
    }
    assert!(tabs > 50, "the walk reached only {tabs} tabs");
    assert!(bad.is_empty(), "rows with controls after a field:\n{}", bad.join("\n"));
}
