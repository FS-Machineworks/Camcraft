//! The incomplete plan warning (#4715): a planner that did not plan a
//! level as asked (the path kernel's named gap, #3933) keeps its path, the
//! operation shows it, and the post is held until the user changes the
//! operation (AGENTS.md Prime Directive: "mark it incomplete").
//!
//! Provenance: our own design record `docs/decisions/4715-incomplete-held.md`.
//! No vendor material consulted.

/// Why a level is not as asked, in a [`super::Warning::PlanIncomplete`].
/// The variant names are a file format (the cache of the project file).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncompleteCause {
    /// A stage did not plan the level as asked; its notes give the reason.
    #[default]
    NotAsAsked,
    /// The offset spiral breaks: a revolution cannot stay in the band
    /// between two rings, and the next ring is a cut of its own (#3933).
    SpiralBreak,
}

/// The text of [`super::Warning::PlanIncomplete`]: the place, the reason
/// and the Z level of the first gap, and what the user does.
pub(super) fn write_incomplete(
    f: &mut core::fmt::Formatter<'_>,
    gaps: usize,
    at_xyz: [f64; 3],
    cause: IncompleteCause,
) -> core::fmt::Result {
    let [x, y, z] = at_xyz;
    let why = match cause {
        IncompleteCause::SpiralBreak => "the offset spiral breaks",
        IncompleteCause::NotAsAsked => "a stage did not plan the level as asked",
    };
    write!(
        f,
        "incomplete: {why} at ({x:.3}, {y:.3}) at Z {z:.3} ({gaps} gap{} on that level) - the path is shown, \
         the notes give the reason; change the operation and generate it again (the post is held)",
        if gaps == 1 { "" } else { "s" }
    )
}
