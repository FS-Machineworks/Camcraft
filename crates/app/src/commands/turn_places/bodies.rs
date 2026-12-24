//! #8605: a part that is tagged as a fixture moves with the fixture commands
//! (a move, a turn, a place on a plate, an edit of what it stands on). An
//! operation can still cut it: a soft jaw is cut in one setup and holds the
//! part in the next. So these moves carry the places of its operations too.
//!
//! An operation on the stock cuts the body too: its places belong to the part
//! in the stock ([`stock_of`], as `MoveModel` reads it).
//!
//! Only [`BodyMoves`] writes such a pose, and it cannot exist without the
//! carry, so a new fixture command cannot forget it. Provenance: our own
//! fixture and setup frame laws.

use flecs_ecs::prelude::{Entity, World};

use super::Changes;
use crate::commands::CommandError;
use crate::commands::move_model::aligned_owner;
use crate::fixture_clash::{PENETRATION_MM, clash, place};
use crate::geometry::Triangle;
use crate::model;
use crate::plate::RiderMove;
use crate::setup_align::compose;
use crate::stock::StockShape;

/// The bodies that a fixture command moves, with what goes with them.
pub(crate) struct BodyMoves {
    moves: Vec<RiderMove>,
    places: Vec<Changes>,
}

impl BodyMoves {
    /// Refused by name when a stored place cannot go with its body.
    pub(crate) fn new(world: &World, moves: Vec<RiderMove>) -> Result<Self, CommandError> {
        // A fixture moves no stock, so no DXF profile rides here.
        let places = moves.iter().map(|m| Changes::model(world, &m.name, m.before, m.after, |_| None)).collect::<Result<_, _>>()?;
        Ok(Self { moves, places })
    }

    /// A command that moves no body.
    pub(crate) fn none() -> Self {
        Self { moves: Vec::new(), places: Vec::new() }
    }

    pub(crate) fn list(&self) -> &[RiderMove] {
        &self.moves
    }

    /// Write the poses and the places: after the move, or before it on undo.
    pub(crate) fn write(&self, world: &World, forward: bool) {
        for places in &self.places {
            places.write(world, forward);
        }
        for m in &self.moves {
            if let Some(e) = model::find_by_name(world, &m.name) {
                model::set_transform(world, &e, if forward { m.after } else { m.before });
            }
        }
    }
}

/// A vise or a plate that CamCraft made. An imported vise can be a part too:
/// nothing in the document says which one it is.
pub(super) fn is_workholding(world: &World, body: &str) -> bool {
    let def = model::find_by_name(world, body).and_then(|e| crate::fixture::def_of(world, &e));
    def.is_some_and(|d| d.vise.is_some() || d.plate.plate.is_some())
}

/// The stocks that the fixture `body` is the part of: a stock made from it,
/// and, when the document has no other part, each stock that it stands in. A
/// vise or a clamp touches the stock from outside, so it is the part of none.
pub(super) fn stock_of(world: &World, body: &str) -> Vec<String> {
    let Some(entity) = model::find_by_name(world, body) else { return Vec::new() };
    let only_part = model::model_entities(world).iter().all(|(n, e)| n == body || model::is_fixture(world, e));
    model::named_entities(world)
        .into_iter()
        .filter(|(name, stock)| match model::stock_def_of(world, stock) {
            Some(StockShape::FromModel { source }) => source == body,
            Some(_) => only_part && stands_in(world, &entity, name, stock),
            None => false,
        })
        .map(|(name, _)| name)
        .collect()
}

/// Whether the body lies in the block, or reaches into it. As a fixture it is
/// read in the frame of the setup; as the part that it was, a turned setup
/// turns it.
fn stands_in(world: &World, body: &Entity, name: &str, stock: &Entity) -> bool {
    let (Some(raw), Some(block)) = (model::facets_of(world, body), model::world_facets(world, stock)) else { return false };
    let at = model::transform_of(world, body).unwrap_or_default();
    let poses = [Some(at), aligned_owner(world, name).map(|a| compose(a, at))];
    poses.into_iter().flatten().any(|pose| {
        let tris: Vec<Triangle> = raw.iter().map(|t| place(*t, pose)).collect();
        within(&tris, &block) || clash(&tris, &block).is_some()
    })
}

/// Whether the box of `inner` lies in the box of `outer`: a part as large as
/// its stock touches it on each side and sinks nowhere.
fn within(inner: &[Triangle], outer: &[Triangle]) -> bool {
    let span = |tris: &[Triangle], axis: fn(&crate::geometry::Point3) -> f64| {
        tris.iter().flat_map(|t| [t.a, t.b, t.c]).map(|p| axis(&p)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
    };
    let axes: [fn(&crate::geometry::Point3) -> f64; 3] = [|p| p.x, |p| p.y, |p| p.z];
    !inner.is_empty()
        && axes.into_iter().all(|axis| {
            let (a, b) = (span(inner, axis), span(outer, axis));
            a.0 >= b.0 - PENETRATION_MM && a.1 <= b.1 + PENETRATION_MM
        })
}
