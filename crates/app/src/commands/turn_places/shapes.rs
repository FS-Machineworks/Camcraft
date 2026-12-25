//! #8880: a copy keeps its places, but the part can get another shape before
//! the paste: another document, or an update of the model. The pose is the
//! same then, so the places would stay with no word. Provenance: our own
//! geometry signature and review note laws.

use std::hash::Hasher;

use flecs_ecs::prelude::{Entity, World};

use super::bodies::can_cut;
use crate::schema::Operation;
use crate::{model, sketch};

/// The review note of a paste; the user can clear it (`MarkOperationReviewed`).
pub const SHAPE: &str = "the part has another shape than when this operation was copied: check the places and the heights, or pick them again";

/// The bodies that an operation can cut, each with its shape. A stock stands
/// for the bodies in it: a turn of the part can fit a new box around the same
/// part, and that is not another shape. A stock with no body in it, and
/// another body in the stock, are the question of [`super::LOOSE`].
#[derive(Clone)]
pub(super) struct Shapes(Vec<(String, Option<u64>)>);

impl Shapes {
    pub(super) fn of(world: &World, op: &Operation) -> Self {
        let shaped = |body: String| {
            let shape = shape_of(world, &body);
            (body, shape)
        };
        Self(can_cut(world, op).into_iter().map(shaped).collect())
    }

    /// Ask for a review when a body of the copy has another shape here, or is
    /// not here.
    pub(super) fn check(&self, world: &World, notes: &mut Vec<String>) {
        if self.0.iter().any(|(body, shape)| shape_of(world, body) != *shape) && !notes.iter().any(|n| n == SHAPE) {
            notes.push(SHAPE.to_owned());
        }
    }
}

fn shape_of(world: &World, body: &str) -> Option<u64> {
    shape(world, &model::find_by_name(world, body)?)
}

/// The shape of a body or of a sketch, without its position and its turn.
pub(super) fn shape(world: &World, e: &Entity) -> Option<u64> {
    sketch::sketch_of(world, e).map_or_else(
        || model::geometry_signature(world, e),
        |sketch| {
            let mut h = std::hash::DefaultHasher::new();
            crate::operation::write_sketch_digest(&sketch, &mut h);
            Some(h.finish())
        },
    )
}
