//! The widest stepover of a tool (#8136 rings, #8407 rows, #8540 the 2D
//! Pocket), for the kinds that space passes by the stepover: 3D Pocket,
//! Rotary Offset, Multi-Axis Rough and 2D Pocket.
//!
//! A point in the middle of the last ring can stand a whole stepover from
//! it. A tool with a flat at its tip (`Tool::face_width`) cuts that point to
//! the floor up to half the flat. A ball has no flat: at `s` from its centre
//! line it leaves `r - sqrt(r^2 - s^2)`, so its stepover is held to the one
//! that leaves a ridge of [`BALL_RIDGE`] of its diameter. Rotary Offset and
//! Multi-Axis Rough take a ball only, so a ball cannot be refused outright.
//! A point between two rows (Zigzag, Auto) stands at most half a stepover
//! from the nearer one, so rows take two times the stepover of rings. Auto
//! lays rows in these kinds on each outline (`machining3d::hsm`). The 2D
//! Pocket lays the rings of Waterline under Auto on a round outline at half
//! a stepover and under (`PocketStrategy::resolve`), so there Auto reads the
//! limit of the rings and above it the limit of the rows (#8540).
//! Provenance: plane geometry of a disc and a sphere; our own limit.

use super::{GenError, OpParams};
use crate::machining2d::PocketStrategy;
use crate::tools::Tool;

/// The highest ridge a ball may leave between passes, as a part of its
/// diameter. A tenth gives a stepover of 0.3 diameters for rings.
const BALL_RIDGE: f64 = 0.1;

/// Under this width (mm) a tip has no flat to clear a floor with.
const NO_FLAT: f64 = 1e-3;

const TOL: f64 = 1e-9;

/// The widest stepover at which the rings of `tool` leave no post, mm.
fn limit(tool: &Tool) -> f64 {
    let flat = tool.face_width();
    if flat >= NO_FLAT {
        return flat * 0.5;
    }
    let (r, ridge) = (tool.diameter * 0.5, tool.diameter * BALL_RIDGE);
    (r * r - (r - ridge) * (r - ridge)).max(0.0).sqrt()
}

/// The strategy and the stepover of a kind that spaces passes by it, and
/// whether the kind is the 2D Pocket (#8540).
fn spaced(params: &OpParams) -> Option<(PocketStrategy, f64, bool)> {
    match params {
        OpParams::Pocket3D { strategy, stepover, .. }
        | OpParams::RotaryOffset { strategy, stepover, .. }
        | OpParams::MultiAxisRough { strategy, stepover, .. } => Some((*strategy, *stepover, false)),
        OpParams::Pocket { strategy, stepover, .. } => Some((*strategy, *stepover, true)),
        _ => None,
    }
}

/// The widest stepover of `how` at `step` with `tool`, and whether the
/// passes are rings; `None` where the passes step by the load. #8540: the
/// 2D Pocket lays the rings of Waterline under Auto on a round outline at
/// half a stepover and under (`PocketStrategy::resolve`), so there Auto
/// reads the limit of the rings and above it the limit of the rows.
fn most_of(tool: &Tool, how: PocketStrategy, step: f64, pocket: bool) -> Option<(f64, bool)> {
    match how {
        PocketStrategy::Waterline => Some((limit(tool), true)),
        PocketStrategy::Zigzag => Some((limit(tool) * 2.0, false)),
        PocketStrategy::Auto if pocket && step <= tool.diameter * 0.5 + TOL => Some((limit(tool), true)),
        PocketStrategy::Auto => Some((limit(tool) * 2.0, false)),
        PocketStrategy::Adaptive | PocketStrategy::OffsetRings => None,
    }
}

/// Whether the Waterline stepover of a 3D kind is over the limit of `tool`
/// (#8136's salt; the 2D Pocket carries the #8540 salt).
pub(super) fn rings_too_wide(tool: &Tool, params: &OpParams) -> bool {
    spaced(params).is_some_and(|(how, step, pocket)| !pocket && how == PocketStrategy::Waterline && step > limit(tool) + TOL)
}

/// Whether #8407 refuses `params` with `tool`: rows wider than the tip
/// clears. A tool that is flat over its whole diameter has the same limit as
/// before. The 2D Pocket carries the #8540 salt, not this one.
pub(super) fn rows_too_wide(tool: &Tool, params: &OpParams) -> bool {
    let shaped = tool.face_width() < tool.diameter - TOL;
    shaped
        && spaced(params)
            .is_some_and(|(how, step, pocket)| !pocket && matches!(how, PocketStrategy::Zigzag | PocketStrategy::Auto) && step > limit(tool) * 2.0 + TOL)
}

/// Whether #8540 refuses `params` with `tool`: a 2D Pocket stepover wider
/// than the tip clears at the floor. The stamp and the door read this one
/// predicate.
pub(super) fn pocket_too_wide(tool: &Tool, params: &OpParams) -> bool {
    spaced(params).is_some_and(|(how, step, pocket)| {
        pocket
            && most_of(tool, how, step, pocket).is_some_and(|(most, rings)| {
                step > most + TOL && (rings || tool.face_width() < tool.diameter - TOL)
            })
    })
}

/// Refuses by name a stepover that leaves posts or ridges between the
/// passes. Rows of a tool that is flat over its whole diameter are held to
/// the diameter by the planner (`Pocket3DParams::validate`,
/// `PocketParams::validate`).
pub(super) fn check(tool: &Tool, params: &OpParams) -> Result<(), GenError> {
    let Some((how, step, pocket)) = spaced(params) else { return Ok(()) };
    let Some((most, rings)) = most_of(tool, how, step, pocket) else { return Ok(()) };
    let (d, flat) = (tool.diameter, tool.face_width());
    if step <= most + TOL || (!rings && flat >= d - TOL) {
        return Ok(());
    }
    let name = match how {
        PocketStrategy::Waterline => "Waterline",
        PocketStrategy::Zigzag => "Zigzag",
        _ => "Auto",
    };
    let why = if flat < NO_FLAT {
        format!("the {d:.3} mm tool has no flat at its tip, and a wider step leaves ridges over {:.3} mm", d * BALL_RIDGE)
    } else if !rings {
        format!("the {flat:.3} mm flat at the tip of the {d:.3} mm tool")
    } else if flat < d - TOL {
        format!("half the {flat:.3} mm flat at the tip of the {d:.3} mm tool")
    } else {
        "half the tool diameter".to_owned()
    };
    // Rounded down, so the value in the text is always accepted.
    let most = (most * 1e3 + 1e-6).floor() * 1e-3;
    Err(GenError::Invalid(format!(
        "stepover {step:.3} mm leaves bands the tool cannot reach (at most {most:.3} mm for the {name} strategy: {why})"
    )))
}