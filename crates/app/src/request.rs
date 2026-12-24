//! Serializable app-owned domain command requests (#6898, WP20 of #6875).
//!
//! First slice: provides a `Serialize` + `Deserialize` [`Request`] enum for
//! core document/setup/tool/entity domain commands and dispatches them through
//! [`Session::apply`] / [`Session::replay`], giving deterministic replay,
//! JSON round-tripping, and logging parity without coupling callers to UI
//! `CommandKind` or `flecs_ecs`.
//!
//! Provenance: our own design over existing `camcraft_app::commands`.

use serde::{Deserialize, Serialize};

use crate::commands::set_wcs::SetWcsOrigin;
use crate::commands::set_wcs_flip::SetWcsFlip;
use crate::commands::tool_number::SetToolNumber;
use crate::commands::{
    DeleteEntity, DeleteTool, DuplicateModel, DuplicateTool, FaceToSize, FaceToSizeSpec,
    LoadMachine, RenameTool, SetPartInSpindle, SetSetupWcsFromPivot, SetSetupWorkholdingRpm,
    SetSheetJob, SetStock, SetStockMaterial, SetStockSourceOnly, SetTableStation, SetUnits,
};
use crate::geometry::Point3;
use crate::part_in_spindle::{Holding, TableStation};
use crate::schema::Location;
use crate::session::Session;
use crate::sheet_job::SheetJob;
use crate::stock::StockShape;
use crate::tools::WorkMaterial;
use crate::units::Unit;

/// Serializable length unit matching [`Unit`] without adding `serde` to `camcraft-geometry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LengthUnit {
    Millimeters,
    Inches,
}

impl From<LengthUnit> for Unit {
    fn from(u: LengthUnit) -> Self {
        match u {
            LengthUnit::Millimeters => Unit::Millimeters,
            LengthUnit::Inches => Unit::Inches,
        }
    }
}

impl From<Unit> for LengthUnit {
    fn from(u: Unit) -> Self {
        match u {
            Unit::Millimeters => LengthUnit::Millimeters,
            Unit::Inches => LengthUnit::Inches,
        }
    }
}

/// Serializable domain mutation dispatched through [`Session::apply`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Undo,
    Redo,
    SetUnits { unit: LengthUnit },
    SetStockBox { dx: f64, dy: f64, dz: f64, pos: [f64; 3], rot: [f64; 4] },
    SetStockCylinder { diameter: f64, height: f64, pos: [f64; 3], rot: [f64; 4] },
    SetStockFromModel { source: String, pos: [f64; 3], rot: [f64; 4] },
    SetRawStockOnly { raw_only: bool },
    SetStockMaterial { material: Option<String> },
    SetWcs { pos: [f64; 3], rot: [f64; 4] },
    SetWcsFlip { flip: [bool; 3] },
    ClearMachine,
    LoadBuiltinMachine { name: String },
    SetToolNumber { name: String, number: Option<u32> },
    DeleteTool { name: String },
    DuplicateTool { name: String },
    RenameTool { from: String, to: String },
    DeleteEntity { name: String },
    DuplicateModel { source: String, new_name: Option<String> },
    SetSetupWorkholdingRpm { setup: String, max_rpm: Option<f64> },
    SetSetupWcsFromPivot { setup: String, value: Option<[f64; 3]> },
    SetSheetJob { job: Option<SheetJob> },
    SetPartInSpindle { setup: String, holding: Option<Holding> },
    SetTableStation { setup: String, tool: String, station: Option<TableStation> },
    FaceToSize {
        name: Option<String>,
        tool: String,
        stock: Option<[f64; 3]>,
        top_z: f64,
        final_z: f64,
        stepdown: f64,
        stepover: f64,
        climb: bool,
        feed: f64,
        plunge_feed: f64,
    },
}

impl Request {
    /// Stable snake_case verb name for logging and replay records.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Request::Undo => "undo",
            Request::Redo => "redo",
            Request::SetUnits { .. } => "set_units",
            Request::SetStockBox { .. } => "set_stock_box",
            Request::SetStockCylinder { .. } => "set_stock_cylinder",
            Request::SetStockFromModel { .. } => "set_stock_from_model",
            Request::SetRawStockOnly { .. } => "set_raw_stock_only",
            Request::SetStockMaterial { .. } => "set_stock_material",
            Request::SetWcs { .. } => "set_wcs",
            Request::SetWcsFlip { .. } => "set_wcs_flip",
            Request::ClearMachine => "clear_machine",
            Request::LoadBuiltinMachine { .. } => "load_builtin_machine",
            Request::SetToolNumber { .. } => "set_tool_number",
            Request::DeleteTool { .. } => "delete_tool",
            Request::DuplicateTool { .. } => "duplicate_tool",
            Request::RenameTool { .. } => "rename_tool",
            Request::DeleteEntity { .. } => "delete_entity",
            Request::DuplicateModel { .. } => "duplicate_model",
            Request::SetSetupWorkholdingRpm { .. } => "set_setup_workholding_rpm",
            Request::SetSetupWcsFromPivot { .. } => "set_setup_wcs_from_pivot",
            Request::SetSheetJob { .. } => "set_sheet_job",
            Request::SetPartInSpindle { .. } => "set_part_in_spindle",
            Request::SetTableStation { .. } => "set_table_station",
            Request::FaceToSize { .. } => "face_to_size",
        }
    }

    /// Encode this request as JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Decode a request from JSON.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

fn loc(pos: [f64; 3], rot: [f64; 4]) -> Location {
    Location { pos: Point3::new(pos[0], pos[1], pos[2]), rot }
}

/// Apply one [`Request`] to `session`.
///
/// Returns `Ok(true)` when the document changed, `Ok(false)` for a no-op
/// (`Undo`/`Redo` with an empty stack), or `Err(reason)` on validation refusal.
pub(crate) fn apply(session: &mut Session, request: &Request) -> Result<bool, String> {
    let err = |e: crate::commands::CommandError| e.to_string();
    match request {
        Request::Undo => Ok(session.undo()),
        Request::Redo => Ok(session.redo()),
        Request::SetUnits { unit } => {
            let cmd = SetUnits::new(session.world(), (*unit).into()).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetStockBox { dx, dy, dz, pos, rot } => {
            let cmd = SetStock::new(session.world(), StockShape::Box { dx: *dx, dy: *dy, dz: *dz }, loc(*pos, *rot)).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetStockCylinder { diameter, height, pos, rot } => {
            let cmd = SetStock::new(session.world(), StockShape::Cylinder { diameter: *diameter, height: *height }, loc(*pos, *rot)).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetStockFromModel { source, pos, rot } => {
            let cmd = SetStock::new(session.world(), StockShape::FromModel { source: source.clone() }, loc(*pos, *rot)).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetRawStockOnly { raw_only } => {
            let cmd = SetStockSourceOnly::new(session.world(), *raw_only).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetStockMaterial { material } => {
            let parsed = match material.as_deref() {
                None => None,
                Some(word) => Some(WorkMaterial::from_word(word).ok_or_else(|| format!("unknown work material '{word}'"))?),
            };
            let cmd = SetStockMaterial::new(session.world(), parsed).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetWcs { pos, rot } => {
            let cmd = SetWcsOrigin::new(session.world(), loc(*pos, *rot)).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetWcsFlip { flip } => {
            let cmd = SetWcsFlip::for_setup(session.world(), None, *flip).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::ClearMachine => {
            let cmd = LoadMachine::new(session.world(), String::new(), None).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::LoadBuiltinMachine { name } => {
            let cmd = LoadMachine::builtin(session.world(), name).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetToolNumber { name, number } => {
            let cmd = SetToolNumber::new(session.world(), name, *number).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::DeleteTool { name } => {
            let cmd = DeleteTool::new(session.world(), name).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::DuplicateTool { name } => {
            let cmd = DuplicateTool::new(session.world(), name).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::RenameTool { from, to } => {
            let cmd = RenameTool::new(session.world(), from, to).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::DeleteEntity { name } => {
            let cmd = DeleteEntity::new(session.world(), name).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::DuplicateModel { source, new_name } => {
            let cmd = DuplicateModel::new(session.world(), source, new_name.as_deref()).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetSetupWorkholdingRpm { setup, max_rpm } => {
            let cmd = SetSetupWorkholdingRpm::new(session.world(), setup, *max_rpm).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetSetupWcsFromPivot { setup, value } => {
            let cmd = SetSetupWcsFromPivot::new(session.world(), setup, *value).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetSheetJob { job } => {
            let cmd = match job {
                Some(j) => SetSheetJob::new(session.world(), *j),
                None => SetSheetJob::clear(session.world()),
            }
            .map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetPartInSpindle { setup, holding } => {
            let cmd = SetPartInSpindle::new(session.world(), setup, *holding).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::SetTableStation { setup, tool, station } => {
            let cmd = match station {
                Some(s) => SetTableStation::put(session.world(), setup, s.clone()),
                None => SetTableStation::remove(session.world(), setup, tool),
            }
            .map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
        Request::FaceToSize { name, tool, stock, top_z, final_z, stepdown, stepover, climb, feed, plunge_feed } => {
            let spec = FaceToSizeSpec::new(name.clone(), tool.clone(), *stock, *top_z, *final_z, *stepdown, *stepover, *climb, *feed, *plunge_feed);
            let cmd = FaceToSize::new(session.world(), &spec).map_err(err)?;
            session.execute(cmd);
            Ok(true)
        }
    }
}

#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
