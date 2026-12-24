//! #8412: a pattern folder repeats its members along the X and Y of the
//! setup. A turn moves copy 1 with the part, and the direction of the copies
//! stays, because it can be the pitch of whole parts on the table. The
//! simulation judges copy 1 only, so no check finds a copy that misses its
//! hole. The post waits until the user marks the direction as reviewed.
//! Provenance: our own pattern folder and review note laws.

use std::collections::HashSet;

use flecs_ecs::prelude::{Entity, World};

use super::Location;
use crate::active_program::is_suppressed;
use crate::commands::pattern_folder::{Moved, set_metas};
use crate::model;
use crate::pattern_folder::{copy_count, folder_of_member, pattern_of};
use crate::program_entry::{effective_setup, sequence};
use crate::schema::{OperationMeta, PatternDef, PatternKind};
use crate::setup_align::alignment;

/// The review note of a member; only the user can clear it (`MarkOperationReviewed`).
pub const DIRECTION: &str = "the part was turned after the direction of its pattern folder was stated: check the direction of the copies, and correct it";

/// Put the note on operation `name` when `delta` turns it and a folder can
/// copy it. A folder or a copy that is switched off counts too: it can be
/// switched on after the turn.
pub(super) fn review(world: &World, name: &str, delta: Location, notes: &mut Vec<String>) {
    if turns(delta) && folder_of_member(world, name).is_some_and(|(_, def)| copy_count(&def.kind) > 1) {
        note(notes, true);
    }
}

/// The folders of `setup` (`None`: of each setup) with a note on the folder
/// itself. An operation can be out of the folder during the turn, and one
/// copy asks nothing: both can change after it, with the old direction.
pub(super) fn folders(world: &World, setup: Option<&str>, delta: Location) -> Moved {
    if !turns(delta) {
        return Vec::new();
    }
    let here = |e: &Entity| setup.is_none() || effective_setup(world, e).as_deref() == setup;
    let folders = sequence(world).into_iter().filter(|(_, e)| pattern_of(world, e).is_some() && here(e));
    folders.filter_map(|(key, _)| row(world, &key, true)).collect()
}

/// What a change of a folder asks. While the folder is noted, each change of
/// its pattern or members puts the note on every member of `after`. No edit
/// clears it: a new direction, count or member does not show that the user
/// looked at each direction. `rows` are the rows that the command writes.
pub(crate) fn ask(world: &World, folder: &str, after: &PatternDef, rows: &mut Moved) {
    if copy_count(&after.kind) < 2 || !model::find_by_name(world, folder).is_some_and(|e| noted(world, &e)) {
        return;
    }
    for key in &after.members {
        match rows.iter_mut().find(|(name, _, _)| name == key) {
            Some((_, _, next)) => note(&mut next.needs_review, true),
            None => rows.extend(row(world, key, true)),
        }
    }
}

/// The folder forgets the turn when the user marks one of its members, which
/// had the note, as reviewed. The review is refused by name while the program
/// does not show the copies of that member: a copy that comes back after it
/// would have the old direction and no note. A row of one copy has a direction
/// that no copy can show yet: with such a row the folder keeps the turn.
pub(crate) fn reviewed(world: &World, member: &str, notes: &[String]) -> Result<Moved, String> {
    let Some((folder, def)) = folder_of_member(world, member).filter(|_| notes.iter().any(|n| n == DIRECTION)) else {
        return Ok(Vec::new());
    };
    let on = |n: u32| !def.disabled_instances.contains(&n);
    // For each row: it has more than one copy, and a copy along it alone is on.
    let rows = match def.kind {
        PatternKind::Linear { count, .. } => vec![(count > 1, (2..=count).any(on))],
        PatternKind::Grid { count1, count2, .. } => vec![
            (count1 > 1, (2..=count1).any(on)),
            (count2 > 1, (1..count2).any(|j| on(count1.saturating_mul(j).saturating_add(1)))),
        ],
    };
    let setup_of = |key: &str| model::find_by_name(world, key).and_then(|e| effective_setup(world, &e));
    let hidden = if def.suppressed {
        Some("the pattern folder is suppressed")
    } else if model::find_by_name(world, member).is_some_and(|e| is_suppressed(world, &e)) {
        Some("the operation is suppressed")
    } else if setup_of(member) != setup_of(&folder) {
        Some("the operation is not in the setup of its pattern folder")
    } else {
        rows.iter().any(|(many, shown)| *many && !shown).then_some("the copies in a direction of its pattern folder are off")
    };
    if let Some(why) = hidden {
        return Err(format!(
            "{member}: {why}, so the program does not show the copies to review - bring them back and review then, or take the operation out of the folder"
        ));
    }
    Ok(row(world, &folder, false).filter(|_| rows.iter().all(|(many, _)| *many)).into_iter().collect())
}

/// Whether a save states that this folder has no open question in a setup
/// that holds its part turned. An older version drops the statement, so a
/// folder that was turned there is found again.
pub(crate) fn checked(world: &World, folder: &Entity) -> bool {
    alignment(world, effective_setup(world, folder).as_deref()).is_some_and(turns) && !noted(world, folder)
}

/// A file of an older version cannot say if the folder or the part came
/// first. So each folder in a turned setup with no statement asks once.
pub(super) fn check_loaded(world: &World, stated: &HashSet<String>) {
    for (key, e) in sequence(world) {
        let Some(def) = pattern_of(world, &e).filter(|_| !stated.contains(&key) && checked(world, &e)) else { continue };
        set_metas(world, &row(world, &key, true).into_iter().collect(), true);
        let mut members = Moved::new();
        ask(world, &key, &def, &mut members);
        set_metas(world, &members, true);
    }
}

/// Whether the part turned under the direction of this folder.
pub(crate) fn noted(world: &World, folder: &Entity) -> bool {
    model::operation_meta_of(world, folder).needs_review.iter().any(|n| n == DIRECTION)
}

fn turns(delta: Location) -> bool {
    let [x, y, z, _] = delta.rot;
    x.abs().max(y.abs()).max(z.abs()) > 1e-9
}

fn note(notes: &mut Vec<String>, on: bool) {
    if !on {
        notes.retain(|n| n != DIRECTION);
    } else if !notes.iter().any(|n| n == DIRECTION) {
        notes.push(DIRECTION.to_owned());
    }
}

/// The row that puts the note on `key` or takes it away, if that changes it.
fn row(world: &World, key: &str, on: bool) -> Option<(String, OperationMeta, OperationMeta)> {
    let meta = model::operation_meta_of(world, &model::find_by_name(world, key)?);
    let mut next = meta.clone();
    note(&mut next.needs_review, on);
    (next != meta).then(|| (key.to_owned(), meta, next))
}
