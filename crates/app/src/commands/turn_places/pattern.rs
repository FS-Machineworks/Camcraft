//! #8412: a pattern folder repeats its members along the X and Y of the
//! setup. A turn moves copy 1 with the part, and the direction of the copies
//! stays, because it can be the pitch of whole parts on the table. The
//! simulation judges copy 1 only, so no check finds a copy that misses its
//! hole. So a folder remembers the turn, and the post waits until the user
//! marks the copies as reviewed.
//!
//! One rule, and no list of the ways to change a folder: the review stores
//! the state that it covers, and the hold compares that state with the state
//! now. Provenance: our own pattern folder and review note laws.

use std::collections::HashSet;

use flecs_ecs::prelude::{Entity, World};

use super::Location;
use crate::model;
use crate::pattern_folder::{PatternReview, PatternTurn, ReviewedMember, copy_count, pattern_of};
use crate::program_entry::{effective_setup, sequence};
use crate::schema::{PatternDef, PatternKind};
use crate::setup_align::{alignment, compose, inverse};

/// The review note of a member; only the user can clear it (`MarkOperationReviewed`).
pub const DIRECTION: &str = "the part was turned after the direction of its pattern folder was stated: check the direction of the copies, and correct it";

/// Folders that a command writes: key, before, after.
pub(crate) type Folders = Vec<(String, PatternDef, PatternDef)>;

pub(crate) fn write(world: &World, rows: &Folders, forward: bool) {
    for (key, before, after) in rows {
        if let Some(e) = model::find_by_name(world, key) {
            e.entity_view(world).set(if forward { after.clone() } else { before.clone() });
        }
    }
}

/// The folders of `setup` (`None`: of each setup) with the turn. It deletes
/// their review. An operation can be out of the folder during the turn, so
/// the folder remembers it, whatever its members and copies are.
pub(super) fn folders(world: &World, setup: Option<&str>, delta: Location) -> Folders {
    if !turns(delta) {
        return Vec::new();
    }
    let rows = sequence(world).into_iter().filter(|(_, e)| setup.is_none() || effective_setup(world, e).as_deref() == setup);
    rows.filter_map(|(key, e)| pattern_of(world, &e).map(|def| (key, def))).map(turned).collect()
}

fn turned((key, before): (String, PatternDef)) -> (String, PatternDef, PatternDef) {
    let after = PatternDef { turn: Some(PatternTurn::default()), ..before.clone() };
    (key, before, after)
}

/// The review notes of an operation: those that it stores, and the note on
/// the copies of its folder. The post, the lists and the review read this.
#[must_use]
pub fn review_notes(world: &World, op: &Entity) -> Vec<String> {
    let mut notes = model::operation_meta_of(world, op).needs_review;
    notes.extend(open(world, op).map(|_| DIRECTION.to_owned()));
    notes
}

/// Whether the copies of this operation wait for a review.
pub(crate) fn waits(world: &World, op: &Entity) -> bool {
    open(world, op).is_some()
}

/// The folder that writes a copy of this operation away from copy 1, after a
/// turn, in a state that no review covers; and that state.
fn open(world: &World, op: &Entity) -> Option<(Entity, PatternDef, PatternReview)> {
    // Each row of the operation list asks this in each frame, so the folders
    // that did not turn cost no name, no sort and no copy.
    let mut turned = Vec::new();
    world.each_entity::<&PatternDef>(|e, def| {
        if def.turn.is_some() && !def.suppressed {
            turned.push((*e, def.clone()));
        }
    });
    if turned.is_empty() {
        return None;
    }
    let name = model::name_of(world, op)?;
    let (folder, def) = turned.into_iter().find(|(_, def)| def.members.contains(&name))?;
    let setup = effective_setup(world, &folder);
    let now = state(world, setup.as_deref(), &def);
    let reviewed = def.turn.as_ref().and_then(|t| t.reviewed.as_ref()).is_some_and(|r| same(r, &now));
    let copies = (2..=copy_count(&def.kind)).any(|n| !def.disabled_instances.contains(&n));
    (!reviewed && copies && effective_setup(world, op) == setup).then_some((folder, def, now))
}

/// The folder with a review of its state now, when `op` waits for one.
pub(crate) fn reviewed(world: &World, op: &Entity) -> Folders {
    let Some((folder, before, now)) = open(world, op) else { return Vec::new() };
    let after = PatternDef { turn: Some(PatternTurn { reviewed: Some(now) }), ..before.clone() };
    model::name_of(world, &folder).map(|key| (key, before, after)).into_iter().collect()
}

fn state(world: &World, setup: Option<&str>, def: &PatternDef) -> PatternReview {
    let member = |key: &String| {
        let e = model::find_by_name(world, key);
        ReviewedMember {
            key: key.clone(),
            setup: e.and_then(|e| effective_setup(world, &e)),
            suppressed: e.is_some_and(|e| crate::active_program::is_suppressed(world, &e)),
        }
    };
    let mut disabled = def.disabled_instances.clone();
    disabled.sort_unstable();
    PatternReview {
        rot: alignment(world, setup).unwrap_or_default().rot,
        kind: def.kind.clone(),
        members: def.members.iter().map(member).collect(),
        disabled,
    }
}

/// A file writes each number in full, but the load makes a direction a unit
/// vector again, and that can change its last digit.
fn same(a: &PatternReview, b: &PatternReview) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9;
    let along = |a: &[f64; 3], b: &[f64; 3]| a.iter().zip(b).all(|(a, b)| near(*a, *b));
    let kind = match (&a.kind, &b.kind) {
        (PatternKind::Linear { dir: d, count: n, spacing: s }, PatternKind::Linear { dir, count, spacing }) => {
            n == count && near(*s, *spacing) && along(d, dir)
        }
        (
            PatternKind::Grid { dir1: d1, count1: n1, spacing1: s1, dir2: d2, count2: n2, spacing2: s2 },
            PatternKind::Grid { dir1, count1, spacing1, dir2, count2, spacing2 },
        ) => n1 == count1 && n2 == count2 && near(*s1, *spacing1) && near(*s2, *spacing2) && along(d1, dir1) && along(d2, dir2),
        _ => false,
    };
    let of = |rot| Location { rot, ..Default::default() };
    kind && !turns(compose(of(a.rot), inverse(of(b.rot)))) && a.disabled == b.disabled && a.members == b.members
}

/// Whether a save must state that this folder did not turn: its setup holds
/// the part turned. An older version drops the statement, so a folder that
/// was turned there is found again.
pub(crate) fn checked(world: &World, folder: &Entity) -> bool {
    alignment(world, effective_setup(world, folder).as_deref()).is_some_and(turns)
        && pattern_of(world, folder).is_some_and(|def| def.turn.is_none())
}

/// A file of an older version cannot say if the folder or the part came
/// first. So each folder in a turned setup with no statement asks once.
pub(super) fn check_loaded(world: &World, stated: &HashSet<String>) {
    let asked = sequence(world).into_iter().filter(|(key, e)| !stated.contains(key) && checked(world, e));
    let rows: Folders = asked.filter_map(|(key, e)| pattern_of(world, &e).map(|def| turned((key, def)))).collect();
    write(world, &rows, true);
}

fn turns(delta: Location) -> bool {
    let [x, y, z, _] = delta.rot;
    x.abs().max(y.abs()).max(z.abs()) > 1e-9
}
