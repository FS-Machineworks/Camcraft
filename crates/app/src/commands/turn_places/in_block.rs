//! Where a body lies against a stock: in it, with a share of it, or away from
//! it (#8605, #8906, #8952). Provenance: our own fixture and setup frame laws.

use flecs_ecs::prelude::{Entity, World};

use super::bodies::carried_stock;
use crate::commands::move_model::aligned_owner;
use crate::fixture_clash::{PENETRATION_MM, clash, place};
use crate::geometry::Triangle;
use crate::model;
use crate::operation::SrcRef;
use crate::schema::{Location, Operation};
use crate::setup_align::compose;

/// Whether the body lies in the block, where the setup of the block holds it.
pub(super) fn lies_in(world: &World, body: &Entity, name: &str, stock: &Entity) -> bool {
    is_at(world, body, name, stock, within)
}

/// Whether the body has a share of the block ([`meets`]).
pub(super) fn has_share(world: &World, body: &Entity, name: &str, stock: &Entity) -> bool {
    is_at(world, body, name, stock, meets)
}

/// Whether the solid of the body is in the block. The jaws of a vise stand round
/// the block and touch it: their boxes meet, and their solids do not.
pub(super) fn sinks_in(world: &World, body: &Entity, name: &str, stock: &Entity) -> bool {
    is_at(world, body, name, stock, |body, block| within(body, block) || (meets(body, block) && clash(body, block).is_some()))
}

/// Whether the move of `body` to `to` takes it out of the carried box that the
/// operation cuts. The box stays where it is, so the places that go along with
/// the body are not in it any more, and from then on the block of the setup says
/// nothing of what is cut: a later move does not bring them back.
pub(super) fn leaves(world: &World, op: &Operation, body: &str, to: Location, stock_moves: impl Fn(&str) -> bool) -> bool {
    let carried = || carried_stock(world, op.setup.as_deref()).filter(|n| op.src == SrcRef::Stock && !stock_moves(n));
    let Some((name, body)) = carried().zip(model::find_by_name(world, body)) else { return false };
    let Some(stock) = model::find_by_name(world, &name) else { return false };
    has_share(world, &body, &name, &stock) && !is_placed(world, &body, to, &name, &stock, meets)
}

fn is_at(world: &World, body: &Entity, name: &str, stock: &Entity, test: fn(&[Triangle], &[Triangle]) -> bool) -> bool {
    is_placed(world, body, model::transform_of(world, body).unwrap_or_default(), name, stock, test)
}

/// [`is_at`] with the body at the place `at`. A turned setup turns each body
/// without a tag (`setup_align::pose_in`), so its place in the document says
/// nothing of the block. A tagged body can be the part too: it has the two places.
fn is_placed(world: &World, body: &Entity, at: Location, name: &str, stock: &Entity, test: fn(&[Triangle], &[Triangle]) -> bool) -> bool {
    let (Some(raw), Some(block)) = (model::facets_of(world, body), model::world_facets(world, stock)) else { return false };
    let turned = aligned_owner(world, name).map(|a| compose(a, at));
    let own = (turned.is_none() || model::is_fixture(world, body)).then_some(at);
    let poses = [own, turned];
    poses.into_iter().flatten().any(|pose| test(&raw.iter().map(|t| place(*t, pose)).collect::<Vec<_>>(), &block))
}

/// The range of the facets along each axis.
fn spans(tris: &[Triangle]) -> [(f64, f64); 3] {
    let axes: [fn(&crate::geometry::Point3) -> f64; 3] = [|p| p.x, |p| p.y, |p| p.z];
    axes.map(|axis| {
        tris.iter().flat_map(|t| [t.a, t.b, t.c]).map(|p| axis(&p)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
    })
}

/// Whether the box of `inner` lies in the box of `outer`: a part as large as
/// its stock touches it on each side and sinks nowhere.
fn within(inner: &[Triangle], outer: &[Triangle]) -> bool {
    !inner.is_empty() && spans(inner).into_iter().zip(spans(outer)).all(|(a, b)| a.0 >= b.0 - PENETRATION_MM && a.1 <= b.1 + PENETRATION_MM)
}

/// Whether the body has a share of the block: it lies in it, or it stands out of
/// it. A body that only touches the block has none.
fn meets(body: &[Triangle], block: &[Triangle]) -> bool {
    within(body, block) || spans(body).into_iter().zip(spans(block)).all(|(a, b)| a.0 < b.1 - PENETRATION_MM && a.1 > b.0 + PENETRATION_MM)
}
