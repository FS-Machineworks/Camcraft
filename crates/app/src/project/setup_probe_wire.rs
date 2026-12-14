//! Conditional project-file version step (`v101`) for setup-managed
//! `"Probe work offset"` operations (#6645).
//! Provenance: our own `.camproj` compatibility format (`project/mod.rs`).

use super::*;

/// v101 (#6645), conditional: at least one operation carries
/// `setup_work_offset_probe: true`. An older reader (up to v100) must refuse
/// the file rather than ignore the unknown key, drop the binding on resave, and
/// post a mismatched `G10` work-offset write without warning. Documents without
/// a managed setup probe keep their existing version.
pub const SETUP_PROBE_PROJECT_VERSION: u32 = 101;
const _: () = assert!(
    SETUP_PROBE_PROJECT_VERSION > super::edge_follow_dto::EDGE_FOLLOW_PROJECT_VERSION
        && SETUP_PROBE_PROJECT_VERSION > super::wcs_pick::DOC_WORK_OFFSET_PROJECT_VERSION
        && SETUP_PROBE_PROJECT_VERSION > super::floor_stock_version::FLOOR_STOCK_PROJECT_VERSION
        && SETUP_PROBE_PROJECT_VERSION > super::file::WCS_FROM_PIVOT_PROJECT_VERSION
        && SETUP_PROBE_PROJECT_VERSION > super::shared_geometry_dto::SHARED_GEOMETRY_PROJECT_VERSION,
    "the setup work-offset probe step of #6645 must stand above every other conditional step"
);
// v101 is not the next ladder number. If PROJECT_VERSION moves, a v101 file
// (the v88 shape plus the key) would read as the new version and skip its
// migrations. Stop the build so that a person maps v101 again.
const _: () = assert!(
    PROJECT_VERSION == 88,
    "v101 (#6645) reads as the v88 shape: map the setup work-offset probe step again when PROJECT_VERSION moves"
);

/// Whether any operation in the file carries `setup_work_offset_probe: true`.
pub(super) fn holds_setup_probe(entities: &[EntityDto]) -> bool {
    entities
        .iter()
        .filter_map(|entity| entity.operation.as_ref())
        .any(|op| op.setup_work_offset_probe)
}

/// The newest version a file can carry over `geometry`, adding v101 above
/// `edge_follow_dto::newest_above`.
pub(super) const fn newest_above(geometry: u32) -> u32 {
    let edge = super::edge_follow_dto::newest_above(geometry);
    if SETUP_PROBE_PROJECT_VERSION > edge {
        SETUP_PROBE_PROJECT_VERSION
    } else {
        edge
    }
}

/// Read a v101 setup-probe file as the v88 shape natively (`OperationDto`
/// reads `setup_work_offset_probe`), and cascade to earlier conditional steps.
pub(super) fn normalize_conditional_versions(file: &mut super::ProjectFile) {
    if file.version == SETUP_PROBE_PROJECT_VERSION
        && SETUP_PROBE_PROJECT_VERSION > super::PROJECT_VERSION
    {
        file.version = super::PROJECT_VERSION;
    }
    super::edge_follow_dto::normalize_conditional_versions(file);
}

/// Reject corrupt files that mark `setup_work_offset_probe: true` on a
/// non-`Probe` operation or without a `G54..G59` `set_wcs` (`0..=5`).
pub(super) fn check(file: &ProjectFile) -> Result<(), ProjectError> {
    for dto in &file.entities {
        let Some(op) = &dto.operation else { continue };
        if !op.setup_work_offset_probe {
            continue;
        }
        match &op.params {
            ParamsDto::Probe(probe) if matches!(probe.set_wcs, Some(slot) if slot <= 5) => {}
            ParamsDto::Probe(_) => {
                return Err(corrupt(format!(
                    "'{}' is marked as a setup work-offset probe without a G54..G59 set_wcs",
                    dto.name
                )));
            }
            _ => {
                return Err(corrupt(format!(
                    "'{}' marks setup_work_offset_probe but is not a Probe operation",
                    dto.name
                )));
            }
        }
    }
    Ok(())
}
