//! Whether the own block of a setup is an old copy of the stock that the setup
//! takes (#8755). The chain of the rest then starts on the real block.
//! Provenance: our own design; the comparison is standard geometry.

use flecs_ecs::prelude::{Entity, World};

use crate::geometry::{Point3, transform_point};
use crate::setup_stock;
use crate::stock::StockShape;

/// Two blocks are the same within this, mm: as the check of #8078.
const SAME: f64 = 1e-3;

/// The points that state a stock, and its diameter (0 for a block or a model):
/// the corners of a box, the two centres of a bar, the points of a model.
fn key_points(world: &World, stock: &Entity) -> Option<(Vec<Point3>, f64)> {
    let at = crate::model::transform_of(world, stock).unwrap_or_default();
    let place = |x, y, z| transform_point(Point3::new(x, y, z), at.pos, at.rot);
    Some(match crate::model::stock_def_of(world, stock)? {
        StockShape::Box { dx, dy, dz } => {
            let side = |i: usize, d: f64| if i == 0 { -d * 0.5 } else { d * 0.5 };
            let corner = |i: usize| place(side(i & 1, dx), side((i >> 1) & 1, dy), if i >> 2 == 0 { 0.0 } else { dz });
            ((0..8).map(corner).collect(), 0.0)
        }
        StockShape::Cylinder { diameter, height } => (vec![place(0.0, 0.0, 0.0), place(0.0, 0.0, height)], diameter),
        StockShape::FromModel { .. } => (crate::model::world_facets(world, stock)?.iter().flat_map(|f| [f.a, f.b, f.c]).collect(), 0.0),
    })
}

/// Whether `setup` takes its stock from the setup before it, and its own block
/// is not that stock now (#8755). A copy that is still right changes no chain,
/// so no stamp and no path of such a document changes.
pub(super) fn is_old(world: &World, setup: Option<&str>) -> bool {
    if !setup_stock::uses_carried_stock(world, setup) {
        return false;
    }
    // A refused carry gives no stock here, and has its own refusal.
    let Some((from, _, turn)) = setup_stock::carried_origin_stock(world, setup) else { return false };
    let block = |setup: Option<&str>| crate::setup::stock_entity(world, setup).and_then(|e| key_points(world, &e));
    let Some((mut real, round)) = block(Some(&from)) else { return false };
    real.iter_mut().for_each(|p| *p = transform_point(*p, turn.pos, turn.rot));
    let Some((own, own_round)) = block(setup) else { return true };
    let near = |a: &Point3, b: &Point3| (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z) <= SAME;
    let ordered = own.len() == real.len() && own.iter().zip(&real).all(|(a, b)| near(a, b));
    // A turned block has its corners in another order. A model keeps its order.
    let all_in = |a: &[Point3], b: &[Point3]| a.len() <= 8 && a.iter().all(|p| b.iter().any(|q| near(p, q)));
    (round - own_round).abs() > SAME || !(ordered || all_in(&own, &real) && all_in(&real, &own))
}
