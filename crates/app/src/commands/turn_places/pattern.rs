//! #8412: a pattern folder repeats its members along the X and Y of the
//! setup. A turn moves copy 1 with the part, and the direction of the copies
//! stays, because it can be the pitch of whole parts on the table. The
//! simulation judges copy 1 only, so no check finds a copy that misses its
//! hole. The post waits until the user states the direction or confirms it.
//! Provenance: our own pattern folder and review note laws.

use flecs_ecs::prelude::World;

use super::Location;
use crate::commands::pattern_folder::Moved;
use crate::model;
use crate::pattern_folder::{copy_count, folder_of_member};
use crate::schema::PatternKind;

/// The review note of a member; the user can confirm it.
pub const DIRECTION: &str = "the part was turned, and the copies of its pattern folder still run in the same direction: check the direction of the pattern";

/// Put the note on operation `name` when `delta` turns it and a folder can
/// copy it. A folder or a copy that is switched off counts too: it can be
/// switched on after the turn.
pub(super) fn review(world: &World, name: &str, delta: Location, notes: &mut Vec<String>) {
    let [x, y, z, _] = delta.rot;
    let turned = x.abs().max(y.abs()).max(z.abs()) > 1e-9;
    if turned
        && !notes.iter().any(|n| n == DIRECTION)
        && folder_of_member(world, name).is_some_and(|(_, def)| copy_count(&def.kind) > 1)
    {
        notes.push(DIRECTION.to_owned());
    }
}

/// The members whose note a new pattern settles: a new direction is the
/// answer to it. A new count or spacing is not.
pub(crate) fn settled(world: &World, members: &[String], before: &PatternKind, after: &PatternKind) -> Moved {
    if directions(before) == directions(after) {
        return Vec::new();
    }
    let row = |key: &String| {
        let meta = model::operation_meta_of(world, &model::find_by_name(world, key)?);
        let mut next = meta.clone();
        next.needs_review.retain(|n| n != DIRECTION);
        (next != meta).then(|| (key.clone(), meta, next))
    };
    members.iter().filter_map(row).collect()
}

fn directions(kind: &PatternKind) -> Vec<[f64; 3]> {
    match kind {
        PatternKind::Linear { dir, .. } => vec![*dir],
        PatternKind::Grid { dir1, dir2, .. } => vec![*dir1, *dir2],
    }
}
