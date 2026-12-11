//! #6537: the tool library's Catalog Add. A catalog tool above the
//! mounted machine's spindle maximum enters the document at that maximum,
//! with its feed scaled, and the status line says so. The click goes
//! through the real Add button.
//! Gate map: covers ui::egui_app::tool_library_dialog, ui::state.
//! Provenance: our own structural tests over the AccessKit tree; the
//! Tormach built-in machine states 10000 rpm.

use egui::accesskit::Role;

use super::tool_library_editor::{H, library_window};
use super::*;
use crate::egui_app::tool_library_dialog::list::ADD;
use crate::state::{CommandKind, ToolSource};

const TOOL: &str = "EM-0300-2FL";

fn catalog_open_on_the_tool() -> H {
    let mut h = shell_harness();
    h.state_mut().state.pending.push_back(CommandKind::LoadBuiltinMachine("Tormach 770MX (ML)".into()));
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Tools").click();
    h.run_steps(2);
    h.state_mut().state.close_tool_in_library();
    if let Some(v) = h.state_mut().state.tool_library.as_mut() {
        v.source = ToolSource::Catalog;
    }
    h.state_mut().state.tool_search = TOOL.to_owned();
    h.run_steps(3);
    h
}

#[test]
fn the_catalog_add_button_holds_the_speed_to_the_machine_and_says_so() {
    let mut h = catalog_open_on_the_tool();
    let catalog_rpm = camcraft_app::tools::catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t.rpm).unwrap_or(0.0);
    assert!(catalog_rpm > 10000.0, "the catalog tool starts above the limit: {catalog_rpm}");
    library_window(&h).get_by_role_and_label(Role::Button, ADD).click();
    h.run_steps(3);
    let st = &h.state().state;
    assert!(st.status.contains("catalog speed 15000 rpm held to the") && !st.status.contains("will be held"), "{}", st.status);
    let tool = super::tool_library_editor::tool(&h, TOOL);
    assert_eq!((tool.rpm, tool.feed), (10000.0, 600.0));
}
