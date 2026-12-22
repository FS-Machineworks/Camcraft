//! What a Rotary Parallel or a Rotary Flow states that its flat or
//! bull-nose seat must refuse by name (#7523).
//!
//! The settings are read as the project file writes them, and each key
//! must be known here. A setting this list does not know is refused, so
//! a new one is never dropped without a word for a flat tool: it holds
//! the program until someone says whether the seat proves it. Every
//! optional setting of the kind stays off the file while it is unset,
//! so a new one that is not used changes nothing.
//!
//! Provenance: our own persistence contract (`project::params_to_json`).

use serde_json::Value;

use crate::machining2d::GenError;
use crate::multiaxis::ShapedOptions;
use crate::operation::OpParams;

/// The settings the seat reads (from the params the kernel takes) or
/// refuses there by name.
const READ: &[&str] = &[
    "tolerance",
    "chord_tolerance",
    "stepover",
    "clearance_z",
    "retract_z",
    "top_z",
    "bottom_z",
    "clearance_r",
    "retract_r",
    "top_r",
    "bottom_r",
    "feed",
    "plunge_feed",
    "climb",
    "lead_deg",
    "lag_deg",
    "max_tilt_deg",
    "stated_axis",
    "picks",
    "stock_to_leave",
];

/// The Rotary Flow settings its seat reads (from the params the kernel
/// takes: the lean, the shift and the link style are refused there by
/// name) or refuses there by name (#7523 slice 2).
const READ_FLOW: &[&str] = &[
    "tolerance",
    "stepover",
    "clearance_z",
    "retract_z",
    "feed",
    "plunge_feed",
    "climb",
    "lead_deg",
    "lag_deg",
    "max_tilt_deg",
    "stated_axis",
    "link_style",
    "lateral_shift",
    "stock_to_leave",
];

/// One kind's settings as the file writes them: its name in a refusal,
/// its key in the file, and the settings its seat reads.
type Kind = (&'static str, &'static str, &'static [&'static str]);
const PARALLEL: Kind = ("Rotary Parallel", "rotary_parallel", READ);
const FLOW: Kind = ("Rotary Flow", "rotary_flow", READ_FLOW);

/// The seat's options for these settings, or the refusal of a setting
/// that nobody has proved for a flat or bull-nose tool.
pub(in crate::operation) fn shaped_options(params: &OpParams, wrap: bool, avoid: bool) -> Result<ShapedOptions, GenError> {
    let leave = if let OpParams::RotaryParallel { stock_to_leave, .. } = params { *stock_to_leave } else { 0.0 };
    let none = ShapedOptions { wrap, leave, avoid, stepdown: false, pass_lead: false };
    stated(&crate::project::params_to_json(params), none)
}

/// [`shaped_options`] for Rotary Flow, which has no wrap passes and no
/// "Do not touch" items.
pub(in crate::operation) fn flow_options(params: &OpParams) -> Result<ShapedOptions, GenError> {
    let leave = if let OpParams::RotaryFlow { stock_to_leave, .. } = params { *stock_to_leave } else { 0.0 };
    let none = ShapedOptions { wrap: false, leave, avoid: false, stepdown: false, pass_lead: false };
    stated_as(FLOW, &crate::project::params_to_json(params), none)
}

fn stated(written: &Value, o: ShapedOptions) -> Result<ShapedOptions, GenError> {
    stated_as(PARALLEL, written, o)
}

fn stated_as((kind, key, read): Kind, written: &Value, mut o: ShapedOptions) -> Result<ShapedOptions, GenError> {
    let refuse = |what: String| GenError::Invalid(format!("{kind} with a flat or bull-nose tool: {what} - use a ball-nose tool"));
    let keys = written.get(key).and_then(Value::as_object).ok_or_else(|| refuse("its settings could not be read".into()))?;
    for key in keys.keys() {
        match key.as_str() {
            "stepdown" | "max_passes" => o.stepdown = true,
            "pass_lead" => o.pass_lead = true,
            k if read.contains(&k) => {}
            k => return Err(refuse(format!("the setting '{k}' is not proved for it yet"))),
        }
    }
    Ok(o)
}

#[cfg(test)]
#[path = "tool_law_shaped_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tool_law_flow_tests.rs"]
mod flow_tests;
