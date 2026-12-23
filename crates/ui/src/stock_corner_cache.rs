//! #8438: the stock-corner read, once per document version.
//!
//! The Work zero page, its footer, the Setups box panel and the Issues
//! card all ask where the material is. The program sim runs when the
//! document changes, not on every frame.
//!
//! Provenance: our own cache, the same shape as the incoming-stock
//! sheet. No vendor material.

use std::collections::HashMap;
use std::sync::Mutex;

use camcraft_app::stock_corner::{self, Read};

use crate::state::State;

struct Slot {
    version: u64,
    by_setup: HashMap<String, Read>,
}

/// Held on [`State`]. An interior lock so a shared `&State` can fill it.
pub struct CornerCache {
    slot: Mutex<Slot>,
}

impl Default for CornerCache {
    fn default() -> Self {
        Self {
            slot: Mutex::new(Slot {
                // Not a real document version, so the first read always misses.
                version: u64::MAX,
                by_setup: HashMap::new(),
            }),
        }
    }
}

impl CornerCache {
    fn lock_slot(&self) -> std::sync::MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The corner read for `setup` (`None`: the active setup). A second ask
/// in the same document version does not run the sim again.
#[must_use]
pub(crate) fn read(state: &State, setup: Option<&str>) -> Read {
    let key = camcraft_app::setup::effective(&state.world, setup)
        .unwrap_or_else(|| setup.unwrap_or("").to_owned());
    {
        let slot = state.stock_corners.lock_slot();
        if slot.version == state.doc_version
            && let Some(found) = slot.by_setup.get(&key)
        {
            return found.clone();
        }
    }
    let ask = if key.is_empty() {
        None
    } else {
        Some(key.as_str())
    };
    let found = stock_corner::read(&state.world, ask);
    let mut slot = state.stock_corners.lock_slot();
    if slot.version != state.doc_version {
        slot.by_setup.clear();
        slot.version = state.doc_version;
    }
    slot.by_setup.insert(key, found.clone());
    found
}

#[cfg(test)]
mod tests {
    use camcraft_app::commands::setup::guide::{SetupGuideBlock, SetupGuideDraft};
    use camcraft_app::commands::{
        ActivateSetup, AddTool, CreateOperation, CreateSetup, GenerateOperation,
        SetSetupStockSource, SetWcsOrigin,
    };
    use camcraft_app::geometry::Point3;
    use camcraft_app::operation::{Height, OpParams, SrcRef};
    use camcraft_app::schema::Location;
    use camcraft_app::setup_stock::StockSource;
    use camcraft_app::tools::catalog;

    use crate::state::State;

    fn face_to_18() -> OpParams {
        OpParams::Face {
            floor_stock: 0.0,
            holes: Default::default(),
            tilt: None,
            stepover: 8.0,
            clearance_z: Height::fixed(25.0),
            cut_z: Height::fixed(18.0),
            top_z: None,
            stepdown: None,
            feed: 800.0,
            plunge_feed: 200.0,
            climb: true,
            blend_turns: false,
            blend_radius: None,
            picks: Default::default(),
        }
    }

    /// The page grid and the Issues row read the material top, not the raw block.
    #[test]
    fn the_page_and_the_issues_row_use_the_material_top() {
        let mut state = State::new();
        let draft = SetupGuideDraft {
            name: Some("S1".into()),
            block: Some(SetupGuideBlock {
                size: [100.0, 60.0, 20.0],
                location: Location {
                    pos: Point3::new(50.0, 30.0, 0.0),
                    ..Location::default()
                },
            }),
            origin: Some(Point3::new(0.0, 0.0, 20.0)),
            ..Default::default()
        };
        draft
            .finish(&state.world, &mut state.history)
            .expect("guide");
        let tool = catalog()
            .into_iter()
            .find(|(n, _)| *n == "EM-0800-4FL")
            .map(|(_, t)| t)
            .expect("tool");
        state.history.execute(
            &state.world,
            AddTool::new(&state.world, "EM-0800-4FL", tool).expect("add"),
        );
        state.history.execute(
            &state.world,
            CreateOperation::new(
                &state.world,
                "Face1",
                "EM-0800-4FL",
                SrcRef::Stock,
                face_to_18(),
            )
            .expect("face"),
        );
        state.history.execute(
            &state.world,
            GenerateOperation::new(&state.world, "Face1").expect("generate"),
        );
        state.history.execute(
            &state.world,
            CreateSetup::new(&state.world, Some("S2"), Some("S1")).expect("S2"),
        );
        state.history.execute(
            &state.world,
            SetSetupStockSource::new(&state.world, "S2", StockSource::FromPrevious).expect("carry"),
        );
        state.history.execute(
            &state.world,
            ActivateSetup::new(&state.world, Some("S2")).expect("active"),
        );

        // The job is built before the first read: a command on the world
        // does not bump `doc_version`, so an earlier read would stick.
        let (box_, what) = crate::interact::anchor_reference(&state).expect("a box");
        assert_eq!(what, "stock box");
        assert!(
            (box_.max.z - 18.0).abs() < 0.05,
            "the page grid is the material top, not Z20: {box_:?}"
        );
        assert!(
            (box_.min.x).abs() < 0.05 && (box_.max.x - 100.0).abs() < 0.05,
            "the face keeps the raw sides: {box_:?}"
        );

        let raw = Location {
            pos: Point3::new(0.0, 0.0, 20.0),
            ..Location::default()
        };
        state.history.execute(
            &state.world,
            SetWcsOrigin::for_setup(&state.world, Some("S2"), raw).expect("store"),
        );
        let rows = crate::egui_app::issues_card::rows::collect(&state);
        let row = rows
            .iter()
            .find(|r| r.cause.contains("off the material"))
            .expect("a distance row");
        assert!(
            row.cause.contains("2.00"),
            "the raw top is 2 mm above what is left: {}",
            row.cause
        );
    }
}
