//! The Browser row menus on the kit (#5952): a secondary click, or Shift+F10
//! on a focused row, opens the kit's own menu (`NodeMenu::Items`) with the
//! row's verbs; the kit gives the arrows, Enter and Escape and the
//! accessible names. This file builds the items from the menu rows
//! (`tree_menu::lines`, `fixture_menu::menu_rows`) and runs the picked one
//! as the same undoable command as before. A tool's Delete and a retype
//! need a second pick, so Enter on a fresh menu never answers a decision.
//! Provenance: our own mapping onto the public menu `Item` of the SolidCraft
//! UI kit (MIT OR Apache-2.0, the pinned rev); no HSMWorks material consulted.

use solidcraft_ui_kit::menu::Item;

use crate::state::{SetupPage, State, TreeMenuTarget};

use super::browser_tree::Leaf;
use super::{fixture_menu, tree_menu};

/// The menu target of row `ix`, if the row has a menu.
pub(super) fn target_of(leaves: &[Leaf], ix: usize) -> Option<TreeMenuTarget> {
    match leaves.get(ix)? {
        Leaf::Op(name) => Some(TreeMenuTarget::Operation(name.clone())),
        Leaf::Entry(name) => Some(TreeMenuTarget::Entry(name.clone())),
        Leaf::SetupOps(_) => Some(TreeMenuTarget::Operations),
        Leaf::Model(name) => Some(TreeMenuTarget::Model { name: name.clone(), row: ix }),
        Leaf::ModelGroup(name) => Some(TreeMenuTarget::ModelGroup { name: name.clone(), row: ix }),
        Leaf::Tool(name) => Some(TreeMenuTarget::Tool { name: name.clone(), row: ix }),
        Leaf::Page(setup, SetupPage::Fixtures) => Some(TreeMenuTarget::Fixtures(setup.clone())),
        _ => None,
    }
}

/// The kit items of row `ix`'s menu (built only while the menu is open).
pub(super) fn items(state: &State, leaves: &[Leaf], ix: usize) -> Vec<Item> {
    let Some(target) = target_of(leaves, ix) else { return Vec::new() };
    match &target {
        TreeMenuTarget::Operation(_) | TreeMenuTarget::Operations | TreeMenuTarget::Entry(_) => tree_menu::lines(state, &target)
            .into_iter()
            .map(|line| match line.code {
                None => Item::heading(&line.text),
                Some(code) => Item::action(&code.to_string(), &line.text, "").on(line.on).keep_open(line.arms),
            })
            .collect(),
        _ => fixture_menu::menu_rows(state, &target)
            .into_iter()
            .enumerate()
            .map(|(k, (text, cmd))| {
                let Some(cmd) = cmd else { return Item::heading(&text) };
                let why = fixture_menu::refused(state, &cmd).map(str::to_owned);
                let decision = fixture_menu::decision(&target, &cmd);
                let armed = decision.is_some_and(|name| matches!(&state.retype_confirm, Some((n, c)) if n == name && *c == tree_menu::MENU_DELETE));
                let text = if armed { format!("Confirm {}", text.to_lowercase()) } else { text };
                Item::action(&k.to_string(), &text, "").off_because(why).keep_open(decision.is_some() && !armed)
            })
            .collect(),
    }
}

/// Run the picked item `id` of row `ix`'s menu. A pick that only arms a
/// second pick leaves the menu target as it is.
pub(super) fn pick(state: &mut State, leaves: &[Leaf], ix: usize, id: &str) {
    let Some(target) = target_of(leaves, ix) else { return };
    // The kit also opens a menu on a press that is no click, which raises no
    // `Act::Menu`: the pick makes the row's setup the active one itself.
    if let Some(Leaf::SetupOps(setup) | Leaf::Page(setup, SetupPage::Fixtures)) = leaves.get(ix) {
        super::browser_pane::focus(state, setup);
    }
    let closed = match &target {
        TreeMenuTarget::Operation(_) | TreeMenuTarget::Operations | TreeMenuTarget::Entry(_) => {
            match id.parse::<usize>() {
                Ok(code) => tree_menu::act(state, &target, code),
                Err(_) => true,
            }
        }
        _ => fixture_menu::pick(state, &target, id),
    };
    if closed {
        state.tree_menu = None;
        state.retype_confirm = None;
    }
}
