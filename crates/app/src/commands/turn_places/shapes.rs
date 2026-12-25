//! #8880: a copy keeps its places, but the part can get another shape before
//! the paste: another document, or an update of the model. The pose is the
//! same then, so the places would stay with no word. Provenance: our own
//! geometry signature and review note laws.

use std::hash::Hasher;

use flecs_ecs::prelude::{Entity, World};

use crate::operation::SrcRef;
use crate::schema::Operation;
use crate::stock::StockShape;
use crate::{model, setup, sketch};

/// The review note of a paste; the user can clear it (`MarkOperationReviewed`).
pub const SHAPE: &str = "the part has another shape than when this operation was copied: check the places and the heights, or pick them again";

/// The bodies that an operation cuts, each with its shape. `None` for the
/// name is the stock of the setup, when the document has no part.
#[derive(Clone)]
pub(super) struct Shapes(Vec<(Option<String>, Option<u64>)>);

impl Shapes {
    pub(super) fn of(world: &World, op: &Operation) -> Self {
        let shaped = |body: Option<String>| {
            let shape = shape_in(world, op, body.as_deref());
            (body, shape)
        };
        Self(bodies(world, op).into_iter().map(shaped).collect())
    }

    /// Hold `op` for a review when a body of the copy has another shape here,
    /// or when the operation cuts none of the bodies of the copy here.
    pub(super) fn check(&self, world: &World, op: &Operation, notes: &mut Vec<String>) {
        let now = bodies(world, op);
        let kept = self.0.iter().all(|(body, shape)| shape_in(world, op, body.as_deref()) == *shape);
        let cut = self.0.is_empty() || self.0.iter().any(|(body, _)| now.contains(body));
        if !(kept && cut) && !notes.iter().any(|n| n == SHAPE) {
            notes.push(SHAPE.to_owned());
        }
    }
}

fn shape_in(world: &World, op: &Operation, body: Option<&str>) -> Option<u64> {
    let stock = || setup::stock_entity_name(world, op.setup.as_deref());
    let e = model::find_by_name(world, &body.map_or_else(stock, str::to_owned))?;
    shape(world, &e)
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

/// A stock stands for the parts in it: a turn of the part can fit a new box
/// around the same part, and that is not another shape.
fn bodies(world: &World, op: &Operation) -> Vec<Option<String>> {
    let names: Vec<&String> = match &op.src {
        SrcRef::Stock => {
            let parts = parts_of(world, &setup::stock_entity_name(world, op.setup.as_deref()));
            return if parts.is_empty() { vec![None] } else { parts };
        }
        SrcRef::Entity(name) => vec![name],
        SrcRef::Selection(items) => items.iter().map(|i| &i.entity).collect(),
    };
    let mut out = Vec::new();
    for name in names {
        let stock = model::find_by_name(world, name).is_some_and(|e| model::is_stock(world, &e));
        let parts = if stock { parts_of(world, name) } else { Vec::new() };
        out.extend(if parts.is_empty() { vec![Some(name.clone())] } else { parts });
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The model that the stock copies, else each part of the document.
fn parts_of(world: &World, stock: &str) -> Vec<Option<String>> {
    if let Some(StockShape::FromModel { source }) = model::find_by_name(world, stock).and_then(|e| model::stock_def_of(world, &e)) {
        return vec![Some(source)];
    }
    let parts = model::model_entities(world).into_iter().filter(|(_, e)| !model::is_fixture(world, e));
    parts.map(|(name, _)| Some(name)).collect()
}
