//! #8412: a pattern folder repeats its members along the X and Y of the
//! setup. A turn moves copy 1 with the part, and the direction of the copies
//! stays, because it can be the pitch of whole parts on the table. The
//! simulation judges copy 1 only, so no check finds a copy that misses its
//! hole. The post waits until the user states the direction or confirms it.
//! Provenance: our own pattern folder and review note laws.

use flecs_ecs::prelude::{Entity, World};

use super::Location;
use crate::commands::pattern_folder::Moved;
use crate::model;
use crate::pattern_folder::{copy_count, folder_of_member, pattern_of};
use crate::program_entry::{effective_setup, sequence};
use crate::schema::{OperationMeta, PatternDef, PatternKind};

/// The review note of a member; the user can confirm it.
pub const DIRECTION: &str = "the part was turned, and the copies of its pattern folder still run in the same direction: check the direction of the pattern";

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

/// Put the note on the operations that come into a folder with an old
/// direction. `rows` are the rows that the command writes.
pub(crate) fn joined(world: &World, folder: &str, before: &PatternDef, members: &[String], rows: &mut Moved) {
    if copy_count(&before.kind) < 2 || !is_noted(world, folder) {
        return;
    }
    for (key, _, next) in rows {
        if members.contains(key) && !before.members.contains(key) {
            note(&mut next.needs_review, true);
        }
    }
}

/// What a new pattern does to the notes of a folder and its members. Each
/// row of copies with a new direction is the answer. A new count or spacing
/// is not, and the first copies in an old direction ask again.
pub(crate) fn settled(world: &World, folder: &str, members: &[String], before: &PatternKind, after: &PatternKind) -> Moved {
    let (old, new) = (axes(before), axes(after));
    let kept = |i: usize| old.get(i).is_some_and(|(dir, _)| *dir == new[i].0);
    let copies = |i: usize| new[i].1 > 1;
    let mut rows = Vec::new();
    if (0..new.len()).any(|i| kept(i) && copies(i)) {
        if is_noted(world, folder) && (0..new.len()).any(|i| kept(i) && copies(i) && old[i].1 < 2) {
            rows.extend(members.iter().filter_map(|key| row(world, key, true)));
        }
    } else if (0..new.len()).any(|i| !kept(i)) {
        rows.extend(members.iter().filter_map(|key| row(world, key, false)));
    }
    if !(0..new.len()).any(kept) {
        rows.extend(row(world, folder, false));
    }
    rows
}

/// Whether the part turned under the direction of this folder.
pub(crate) fn noted(world: &World, folder: &Entity) -> bool {
    model::operation_meta_of(world, folder).needs_review.iter().any(|n| n == DIRECTION)
}

fn is_noted(world: &World, folder: &str) -> bool {
    model::find_by_name(world, folder).is_some_and(|e| noted(world, &e))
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

/// The direction and the count of each row of copies.
fn axes(kind: &PatternKind) -> Vec<([f64; 3], u32)> {
    match *kind {
        PatternKind::Linear { dir, count, .. } => vec![(dir, count)],
        PatternKind::Grid { dir1, count1, dir2, count2, .. } => vec![(dir1, count1), (dir2, count2)],
    }
}
