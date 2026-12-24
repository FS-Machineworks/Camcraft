//! #8605: a part that is tagged as a fixture moves with the fixture commands
//! (a move, a turn, a place on a plate, an edit of what it stands on). An
//! operation can still cut it: a soft jaw is cut in one setup and holds the
//! part in the next. So these moves carry the places of its operations too.
//!
//! An operation on the stock cuts the body too: its places belong to the part
//! in the stock ([`part_in`]).
//!
//! Only [`BodyMoves`] writes such a pose, and it cannot exist without the
//! carry, so a new fixture command cannot forget it. Provenance: our own
//! fixture and setup frame laws.

use flecs_ecs::prelude::{Entity, World};

use super::{Changes, State};
use crate::commands::CommandError;
use crate::commands::move_model::aligned_owner;
use crate::fixture_clash::{PENETRATION_MM, clash, place};
use crate::geometry::Triangle;
use crate::model;
use crate::operation::SrcRef;
use crate::plate::RiderMove;
use crate::schema::{Location, Operation};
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
/// nothing in the document says which one it is. A soft jaw or a block (an
/// accessory), a mod-vise jaw and an extruded profile are cut to fit a part, so
/// they can be the part too: they are not read here. One that only reaches into
/// the stock still carries nothing ([`part_in`]).
pub(super) fn is_workholding(world: &World, body: &str) -> bool {
    let def = model::find_by_name(world, body).and_then(|e| crate::fixture::def_of(world, &e));
    def.is_some_and(|d| d.vise.is_some() || d.plate.plate.is_some())
}

/// The part that the places of an operation belong to. The move of a body,
/// the paste and the load all ask here, so a tag hides the part from none.
#[derive(Clone, PartialEq)]
pub(super) enum Part {
    One(String),
    /// Nothing shows which body it is: each tagged body that can be it.
    Unknown(Vec<String>),
}

/// The operation cuts a tagged body, or not: only the user can say it.
pub const LOOSE: &str = "a fixture that can be the part of this operation was moved: check the places, then confirm the review";

pub(super) fn ask(notes: &mut Vec<String>) {
    if !super::held(notes) && !notes.iter().any(|n| n == LOOSE) {
        notes.insert(0, LOOSE.to_owned());
    }
}

/// The part in a stock: the model it is made from, else the only part of the
/// document (as `MoveModel` reads it), else the only tagged body in the stock.
/// A part that lies beside the stock does not hide a tagged body: when none
/// of the parts stands in the stock, the tagged bodies are asked first.
fn part_in(world: &World, name: &str) -> Part {
    let Some(stock) = model::find_by_name(world, name) else { return Part::Unknown(Vec::new()) };
    if let Some(StockShape::FromModel { source }) = model::stock_def_of(world, &stock) {
        return Part::One(source);
    }
    let (tagged, parts): (Vec<_>, Vec<_>) = model::model_entities(world).into_iter().partition(|(_, e)| model::is_fixture(world, e));
    let bodies: Vec<_> = tagged.into_iter().filter(|(n, _)| !is_workholding(world, n)).collect();
    if bodies.is_empty() || parts.iter().any(|(_, e)| stands_in(world, e, name, &stock).is_some()) {
        return match parts.as_slice() {
            [(only, _)] => Part::One(only.clone()),
            _ => Part::Unknown(Vec::new()),
        };
    }
    let inside: Vec<(String, bool)> = bodies.iter().filter_map(|(n, e)| Some((n.clone(), stands_in(world, e, name, &stock)?))).collect();
    match inside.as_slice() {
        [(only, true)] => Part::One(only.clone()),
        [] => Part::Unknown(bodies.into_iter().chain(parts).map(|(n, _)| n).collect()),
        // A vise that holds the block sinks into it, and is not the part.
        _ => Part::Unknown(inside.into_iter().map(|(n, _)| n).collect()),
    }
}

/// The one entity that the operation has as its source: the stock, or the
/// body or the stock that its picks are on. `None` for picks on several.
fn source_of(world: &World, op: &Operation, setup: Option<&str>) -> Option<String> {
    match &op.src {
        SrcRef::Entity(n) => Some(n.clone()),
        SrcRef::Selection(items) => {
            let first = items.first()?;
            items.iter().all(|i| i.entity == first.entity).then(|| first.entity.clone())
        }
        SrcRef::Stock => Some(crate::setup::stock_entity_name(world, setup)),
    }
}

/// The stock that is the source of the operation, by itself or by a face.
fn stock_of(world: &World, op: &Operation, setup: Option<&str>) -> Option<String> {
    let name = source_of(world, op, setup)?;
    let is_stock = || model::find_by_name(world, &name).is_some_and(|e| model::stock_def_of(world, &e).is_some());
    (op.src == SrcRef::Stock || is_stock()).then_some(name)
}

/// The body that the places of the operation belong to: its one source, or
/// the part in its stock.
pub(super) fn part_of(world: &World, op: &Operation, setup: Option<&str>) -> Part {
    match stock_of(world, op, setup) {
        Some(stock) => part_in(world, &stock),
        None => source_of(world, op, setup).map_or(Part::Unknown(Vec::new()), Part::One),
    }
}

/// The part of a copy at its paste. It is the part of the copy, also when it
/// has a tag now or has left its stock. A stock made from a model names its own.
pub(super) fn part_now(world: &World, op: &Operation, copied: &Part) -> Part {
    let Part::One(name) = copied else { return copied.clone() };
    let setup = op.setup.as_deref();
    let stock = stock_of(world, op, setup);
    let made_from = matches!(stock.as_ref().and_then(|n| model::find_by_name(world, n)).and_then(|e| model::stock_def_of(world, &e)), Some(StockShape::FromModel { .. }));
    if stock.is_none() || made_from || model::find_by_name(world, name).is_none() {
        return part_of(world, op, setup);
    }
    copied.clone()
}

/// Where each body lies that can be the part.
pub(super) fn loose(world: &World, part: &Part) -> Vec<(String, Location)> {
    let Part::Unknown(names) = part else { return Vec::new() };
    names.iter().map(|n| (n.clone(), model::find_by_name(world, n).and_then(|e| model::transform_of(world, &e)).unwrap_or_default())).collect()
}

/// The stocks that the fixture `body` is the part of, and those that it can be
/// the part of. A vise or a clamp beside the stock is the part of none while
/// the document shows the part.
pub(super) fn stocks_of(world: &World, body: &str) -> (Vec<String>, Vec<String>) {
    let (mut owned, mut can_be) = (Vec::new(), Vec::new());
    for (name, stock) in model::named_entities(world) {
        if model::stock_def_of(world, &stock).is_none() {
            continue;
        }
        match part_in(world, &name) {
            Part::One(n) if n == body => owned.push(name),
            Part::Unknown(list) if list.iter().any(|n| n == body) => can_be.push(name),
            _ => {}
        }
    }
    (owned, can_be)
}

/// Each operation with places on one of these stocks asks for a check.
pub(super) fn asked(world: &World, stocks: &[String]) -> Vec<(String, State, State)> {
    let mut out = Vec::new();
    for (name, e) in crate::setup::operation_order(world) {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let cut = match &op.src {
            SrcRef::Stock => stocks.contains(&crate::setup::stock_entity_name(world, op.setup.as_deref())),
            SrcRef::Entity(n) => stocks.contains(n),
            SrcRef::Selection(items) => items.iter().any(|i| stocks.contains(&i.entity)),
        };
        if !cut || !super::stores_places(&op.params) {
            continue;
        }
        let meta = model::operation_meta_of(world, &e);
        let mut next = meta.clone();
        ask(&mut next.needs_review);
        if next != meta {
            out.push((name, State(op.clone(), meta), State(op, next)));
        }
    }
    out
}

/// Whether the body lies in the block (`true`) or only reaches into it
/// (`false`); `None` when it does neither. As a fixture it is
/// read in the frame of the setup; as the part that it was, a turned setup
/// turns it.
fn stands_in(world: &World, body: &Entity, name: &str, stock: &Entity) -> Option<bool> {
    let (raw, block) = (model::facets_of(world, body)?, model::world_facets(world, stock)?);
    let at = model::transform_of(world, body).unwrap_or_default();
    let poses = [Some(at), aligned_owner(world, name).map(|a| compose(a, at))];
    let read = |pose| {
        let tris: Vec<Triangle> = raw.iter().map(|t| place(*t, pose)).collect();
        if within(&tris, &block) { Some(true) } else { clash(&tris, &block).map(|_| false) }
    };
    poses.into_iter().flatten().filter_map(read).max()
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
