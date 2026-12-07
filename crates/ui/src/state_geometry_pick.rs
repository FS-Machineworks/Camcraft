//! The geometry-list command of a viewport pick, and its double-click form
//! (#5890). Provenance: our own routing over `SetOperationGeometry`; no
//! outside source.

use camcraft_app::commands::SetOperationGeometry;
use camcraft_app::operation::GeoSel;

use crate::state::{ErrorScope, State};

impl State {
    /// Run `SetOperationGeometry`. With `replace`, first undo the step the
    /// previous pick made - only if it is still the newest - so a
    /// double-click is one undo step, never two.
    pub(crate) fn set_geometry(&mut self, name: &str, items: Vec<GeoSel>, replace: bool) {
        if replace
            && let Some(id) = self.last_pick_entry.take()
            && self.history.undo_if_top(&self.world, id)
        {
            self.doc_version += 1;
        }
        match SetOperationGeometry::new(&self.world, name, items) {
            Ok(command) => {
                self.history.execute(&self.world, command);
                self.last_pick_entry = self.history.top_id();
                self.doc_version += 1;
                self.status = format!("geometry selection updated for {name}");
            }
            Err(err) => {
                self.refuse(ErrorScope::Operation, format!("geometry selection not updated: {err}"));
            }
        }
    }
}
