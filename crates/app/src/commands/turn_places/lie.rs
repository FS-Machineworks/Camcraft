//! Whether a body lies in a block or has a share of it, by the boxes of the two
//! (#8605, #8906). Provenance: our own fixture and setup frame laws.

use flecs_ecs::prelude::{Entity, World};

use crate::commands::move_model::aligned_owner;
use crate::fixture_clash::{PENETRATION_MM, place};
use crate::geometry::Triangle;
use crate::model;
use crate::schema::Location;
use crate::setup_align::compose;

/// Whether the body passes the test against the block, as it stands or as a
/// turned setup turns it.
pub(super) fn is_at(world: &World, body: &Entity, name: &str, stock: &Entity, test: fn(&[Triangle], &[Triangle]) -> bool) -> bool {
    let turns = std::iter::once(Location::default()).chain(aligned_owner(world, name));
    is_at_one_of(world, body, turns, stock, test)
}

/// Whether the body passes the test against the block after one of `turns`.
pub(super) fn is_at_one_of(world: &World, body: &Entity, turns: impl IntoIterator<Item = Location>, stock: &Entity, test: fn(&[Triangle], &[Triangle]) -> bool) -> bool {
    let (Some(raw), Some(block)) = (model::facets_of(world, body), model::world_facets(world, stock)) else { return false };
    let at = model::transform_of(world, body).unwrap_or_default();
    turns.into_iter().any(|turn| test(&raw.iter().map(|t| place(*t, compose(turn, at))).collect::<Vec<_>>(), &block))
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
pub(super) fn within(inner: &[Triangle], outer: &[Triangle]) -> bool {
    !inner.is_empty() && spans(inner).into_iter().zip(spans(outer)).all(|(a, b)| a.0 >= b.0 - PENETRATION_MM && a.1 <= b.1 + PENETRATION_MM)
}

/// Whether the body has a share of the block: it lies in it, or it stands out of
/// it. A body that only touches the block has none.
pub(super) fn meets(body: &[Triangle], block: &[Triangle]) -> bool {
    within(body, block) || spans(body).into_iter().zip(spans(block)).all(|(a, b)| a.0 < b.1 - PENETRATION_MM && a.1 > b.0 + PENETRATION_MM)
}
