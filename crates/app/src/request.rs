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

use crate::part_in_spindle::{ApproachSide, Holding, SpindleDir, TableStation};
use crate::sheet_job::{SheetCorner, SheetJob, SheetZero};
use crate::units::Unit;

#[path = "request_apply.rs"]
mod request_apply;
pub(crate) use request_apply::apply;

fn required_opt<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer)
}

fn required_opt_into<'de, W, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    W: Deserialize<'de> + Into<T>,
    D: serde::Deserializer<'de>,
{
    Option::<W>::deserialize(deserializer).map(|opt| opt.map(Into::into))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HoldingWire {
    h_register: u32,
    stick_out: f64,
    collet_od: f64,
}

impl From<HoldingWire> for Holding {
    fn from(w: HoldingWire) -> Self {
        Self { h_register: w.h_register, stick_out: w.stick_out, collet_od: w.collet_od }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TableStationWire {
    tool: String,
    work_offset: usize,
    side: ApproachSide,
    spindle: SpindleDir,
}

impl From<TableStationWire> for TableStation {
    fn from(w: TableStationWire) -> Self {
        Self { tool: w.tool, work_offset: w.work_offset, side: w.side, spindle: w.spindle }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SheetJobWire {
    length: f64,
    width: f64,
    thickness: f64,
    z_zero: SheetZero,
    xy_zero: SheetCorner,
    allowance: f64,
    clamp_clearance: f64,
}

impl From<SheetJobWire> for SheetJob {
    fn from(w: SheetJobWire) -> Self {
        Self {
            length: w.length,
            width: w.width,
            thickness: w.thickness,
            z_zero: w.z_zero,
            xy_zero: w.xy_zero,
            allowance: w.allowance,
            clamp_clearance: w.clamp_clearance,
        }
    }
}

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
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields, remote = "Self")]
pub enum Request {
    Undo,
    Redo,
    SetUnits { unit: LengthUnit },
    SetStockBox { dx: f64, dy: f64, dz: f64, pos: [f64; 3], rot: [f64; 4] },
    SetStockCylinder { diameter: f64, height: f64, pos: [f64; 3], rot: [f64; 4] },
    SetStockFromModel { source: String, pos: [f64; 3], rot: [f64; 4] },
    SetRawStockOnly { raw_only: bool },
    SetStockMaterial {
        #[serde(deserialize_with = "required_opt")]
        material: Option<String>,
    },
    SetWcs { pos: [f64; 3], rot: [f64; 4] },
    SetWcsFlip { flip: [bool; 3] },
    ClearMachine,
    LoadBuiltinMachine { name: String },
    SetToolNumber {
        name: String,
        #[serde(deserialize_with = "required_opt")]
        number: Option<u32>,
    },
    DeleteTool { name: String },
    DuplicateTool { name: String },
    RenameTool { from: String, to: String },
    DeleteEntity { name: String },
    DuplicateModel {
        source: String,
        #[serde(deserialize_with = "required_opt")]
        new_name: Option<String>,
    },
    SetSetupWorkholdingRpm {
        setup: String,
        #[serde(deserialize_with = "required_opt")]
        max_rpm: Option<f64>,
    },
    SetSetupWcsFromPivot {
        setup: String,
        #[serde(deserialize_with = "required_opt")]
        value: Option<[f64; 3]>,
    },
    SetSheetJob {
        #[serde(deserialize_with = "required_opt_into::<SheetJobWire, _, _>")]
        job: Option<SheetJob>,
    },
    SetPartInSpindle {
        setup: String,
        #[serde(deserialize_with = "required_opt_into::<HoldingWire, _, _>")]
        holding: Option<Holding>,
    },
    SetTableStation {
        setup: String,
        tool: String,
        #[serde(deserialize_with = "required_opt_into::<TableStationWire, _, _>")]
        station: Option<TableStation>,
    },
    FaceToSize {
        #[serde(deserialize_with = "required_opt")]
        name: Option<String>,
        tool: String,
        #[serde(deserialize_with = "required_opt")]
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

impl Serialize for Request {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Request {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let req = Self::deserialize(&value).map_err(serde::de::Error::custom)?;
        if matches!(req, Request::Undo | Request::Redo | Request::ClearMachine)
            && let Some(obj) = value.as_object()
            && let Some(extra) = obj.keys().find(|k| k.as_str() != "op")
        {
            return Err(serde::de::Error::unknown_field(extra, &["op"]));
        }
        Ok(req)
    }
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

#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
