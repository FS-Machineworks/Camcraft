//! Carry operation coordinates in the same command as their part (#8412).
//! Provenance: our setup alignment law, rigid transforms and hole recognition.
//! Feature IDs, selected heights and guard faces resolve again at generation.

use flecs_ecs::prelude::World;

use super::CommandError;
use crate::geo2d::Point2;
use crate::geometry::{Point3, quat_rotate_point, transform_point};
use crate::operation::{OpParams, SrcRef};
use crate::schema::{Location, Operation, OperationMeta};
use crate::setup_align::{alignment, compose, inverse};
use crate::sketch_model::source_profiles;
use crate::{model, setup, sketch};

mod holes;
pub use holes::{CHECK, REPICK};
pub(crate) use holes::{Review, check_loaded, follows, generation_refusal, held};
#[cfg(test)]
mod tests;

/// A clipboard must remember the pose and recognised places at Copy.
/// Reading the source setup at Paste would lose any intervening turn.
#[derive(Clone)]
pub struct Places {
    /// `None`: a DXF profile with no face to lie on.
    pose: Option<Location>,
    holes: holes::Recognised,
}

/// Where the source of the operation lies in the setup. A DXF profile rides
/// the stock and does not turn with the part (the laws of `sketch`).
fn pose(world: &World, op: &Operation, setup: Option<&str>) -> Option<Location> {
    match source_profiles(world, &op.src).first() {
        Some(profile) => sketch::find(world, profile).and_then(|(e, _)| sketch::world_pose(world, &e)),
        None => Some(part_pose(world, op, setup)),
    }
}

fn part_pose(world: &World, op: &Operation, setup: Option<&str>) -> Location {
    let a = alignment(world, setup).unwrap_or_default();
    let name = match &op.src {
        SrcRef::Entity(n) => n,
        SrcRef::Selection(items) => match items.first() {
            Some(first) if items.iter().all(|i| i.entity == first.entity) => &first.entity,
            _ => return a,
        },
        SrcRef::Stock => {
            let stock = setup::stock_entity_name(world, setup);
            if let Some(crate::stock::StockShape::FromModel { source }) =
                model::find_by_name(world, &stock).and_then(|e| model::stock_def_of(world, &e))
            {
                return model::find_by_name(world, &source).and_then(|e| model::transform_of(world, &e)).map_or(a, |p| compose(a, p));
            }
            let mut parts = model::model_entities(world).into_iter().filter(|(_, e)| !model::is_fixture(world, e));
            return match (parts.next(), parts.next()) {
                (Some((_, e)), None) => model::transform_of(world, &e).map_or(a, |p| compose(a, p)),
                _ => a,
            };
        }
    };
    model::find_by_name(world, name).and_then(|e| model::transform_of(world, &e)).map_or(a, |p| compose(a, p))
}

impl Places {
    #[must_use]
    pub fn copy(world: &World, op: &Operation) -> Self {
        Self { pose: pose(world, op, op.setup.as_deref()), holes: holes::Recognised::of(world, op) }
    }

    /// Re-express a copy before validating it in the target setup.
    pub fn place(&self, world: &World, name: &str, op: &mut Operation, notes: &mut Vec<String>) -> Result<(), CommandError> {
        let target = pose(world, op, op.setup.as_deref());
        if self.pose != target {
            let ride = target.zip(self.pose).map(|(to, from)| compose(to, inverse(from))).ok_or(NO_FACE);
            if let Some(delta) = ridden(op, Some(ride)).map_err(|why| CommandError::Invalid(format!("{name}: {why}")))? {
                carry(name, op, notes, delta, &self.holes)?;
            }
        }
        Ok(())
    }
}

fn carry(name: &str, op: &mut Operation, notes: &mut Vec<String>, delta: Location, found: &holes::Recognised) -> Result<(), CommandError> {
    // The setup has already normalised its absolute pose. Even a small
    // change between two real poses can move a hole far from the pivot.
    if delta == Location::default() {
        return Ok(());
    }
    carry_points(&mut op.params, delta).map_err(|why| CommandError::Invalid(format!("{name}: {why}")))?;
    if !found.carry(&mut op.params, delta) && !held(notes) {
        notes.insert(0, REPICK.to_owned());
    }
    Ok(())
}

/// How the top face of a stock moves with a change: what a DXF profile on it
/// does. An error when the stock has no such face before or after.
pub(super) type Ride = Result<Location, &'static str>;

/// The [`Ride`] from the face before to the face after.
pub(super) fn ride(before: Result<Location, &'static str>, after: Result<Location, &'static str>) -> Ride {
    Ok(compose(after?, inverse(before?)))
}

const NO_FACE: &str = "clear its places before this move: the stock has no flat top face for its DXF profile";

fn ridden(op: &Operation, ride: Option<Ride>) -> Result<Option<Location>, &'static str> {
    match ride {
        Some(Err(_)) if stores_places(&op.params) => Err(NO_FACE),
        Some(Err(_)) | None => Ok(None),
        Some(Ok(delta)) => Ok(Some(delta)),
    }
}

/// Only operations whose values change occupy space in undo history.
pub(super) struct Changes(Vec<(String, State, State)>);
#[derive(PartialEq)]
struct State(Operation, OperationMeta);

impl Changes {
    pub(super) fn setup(world: &World, name: &str, old: Option<Location>, new: Option<Location>, profile: Option<Ride>) -> Result<Self, CommandError> {
        let delta = compose(new.unwrap_or_default(), inverse(old.unwrap_or_default()));
        Self::collect(world, |op| {
            // Indexed planes are defined only on the part as modelled.
            // setup_align::generation_problem refuses them under *any*
            // alignment. Keep their document coordinates for the return
            // to As modelled. MoveModel, below, moves the document itself.
            if op.params.tilt().is_some() || !setup::belongs(world, op.setup.as_deref(), name) {
                return Ok(None);
            }
            // A DXF profile does not turn with the part. It lies on the
            // stock, and a turn can put the stock at another place.
            if source_profiles(world, &op.src).is_empty() { Ok(Some(delta)) } else { ridden(op, profile) }
        }, false)
    }

    pub(super) fn model(world: &World, name: &str, old: Location, new: Location, ride: impl Fn(&str) -> Option<Ride>) -> Result<Self, CommandError> {
        if new == old {
            return Ok(Self(Vec::new()));
        }
        let delta = compose(new, inverse(old));
        let stock_moves = |n: &str| ride(n).is_some();
        Self::collect(world, |op| {
            // A profile goes where its stock goes. A square stock that is
            // fitted again moves with no turn, so read its own face.
            if !source_profiles(world, &op.src).is_empty() {
                return ridden(op, ride(&setup::stock_entity_name(world, op.setup.as_deref())));
            }
            let follows = match &op.src {
                SrcRef::Entity(n) => n == name || stock_moves(n),
                SrcRef::Stock => stock_moves(&setup::stock_entity_name(world, op.setup.as_deref())),
                SrcRef::Selection(items) => items.iter().any(|i| i.entity == name || stock_moves(&i.entity)),
            };
            let a = alignment(world, op.setup.as_deref()).unwrap_or_default();
            Ok(follows.then(|| compose(a, compose(delta, inverse(a)))))
        }, true)
    }

    fn collect(world: &World, change: impl Fn(&Operation) -> Result<Option<Location>, &'static str>, single_move: bool) -> Result<Self, CommandError> {
        let mut edits = Vec::new();
        for (name, e) in setup::operation_order(world) {
            let Some(op) = model::operation_of(world, &e) else { continue };
            let Some(delta) = change(&op).map_err(|why| CommandError::Invalid(format!("{name}: {why}")))? else { continue };
            let found = holes::Recognised::of(world, &op);
            let meta = model::operation_meta_of(world, &e);
            let mut next = State(op.clone(), meta.clone());
            carry(&name, &mut next.0, &mut next.1.needs_review, delta, &found)?;
            let prev = State(op, meta);
            if prev != next {
                if single_move && let SrcRef::Selection(items) = &prev.0.src
                    && items.windows(2).any(|pair| pair[0].entity != pair[1].entity)
                    && source_profiles(world, &prev.0.src).is_empty()
                {
                    return Err(CommandError::Invalid(format!("{name}: these places belong to more than one part")));
                }
                edits.push((name, prev, next));
            }
        }
        Ok(Self(edits))
    }

    pub(super) fn write(&self, world: &World, forward: bool) {
        for (name, before, after) in &self.0 {
            if let Some(e) = model::find_by_name(world, name) {
                let State(op, meta) = if forward { after } else { before };
                e.entity_view(world).set(op.clone());
                if before.1 != after.1 {
                    e.entity_view(world).set(meta.clone());
                }
            }
        }
    }
}

/// Whether the operation holds a coordinate of the setup frame: a turn in
/// the plane changes it, or is refused. A tilted plane is not one here: any
/// turned setup refuses it at generation. The places on a DXF profile are
/// asked before this (`holes::follows`): no alignment moves them.
fn stores_places(params: &OpParams) -> bool {
    let quarter = Location { pos: Point3::new(1.0, 2.0, 3.0), rot: [0.0, 0.0, 0.5_f64.sqrt(), 0.5_f64.sqrt()] };
    let mut moved = params.clone();
    holes::stated(params) || (params.tilt().is_none() && (carry_points(&mut moved, quarter).is_err() || moved != *params))
}

fn vertical(delta: Location) -> Option<bool> {
    let axis = quat_rotate_point(delta.rot, Point3::new(0.0, 0.0, 1.0));
    (axis.x.hypot(axis.y) < 1e-10 && (axis.z.abs() - 1.0).abs() < 1e-10).then_some(axis.z < 0.0)
}

fn carry_points(params: &mut OpParams, delta: Location) -> Result<(), &'static str> {
    // A stated entry includes the operator's promise that the hole exists
    // to the given depth. Never transfer that promise to a new placement.
    if params.links().is_some_and(|l| l.approach.typed_hole.is_some()) {
        return Err("clear the typed entry hole before moving the part");
    }
    if let Some(Some(tilt)) = params.tilt_slot() {
        // A translation preserves the index and its local coordinates.
        // Never infer new machine angles or remove the aligned-tilt gate.
        let [x, y, z, _] = delta.rot;
        if x.abs().max(y.abs()).max(z.abs()) > 1e-14 {
            return Err("clear the tilted plane before turning the part");
        }
        let [x, y, z] = tilt.origin;
        let mut moved = *tilt;
        moved.origin = [x + delta.pos.x, y + delta.pos.y, z + delta.pos.z];
        if !moved.is_sane() {
            return Err("the tilted plane would be outside the drawing");
        }
        *tilt = moved;
        return Ok(());
    }
    let at = |xy: Point2, z| transform_point(Point3::new(xy.x, xy.y, z), delta.pos, delta.rot);
    let xy = |point: &mut Point2| {
        if vertical(delta).is_none() {
            return Err("a point without a height cannot follow this turn");
        }
        let p = at(*point, 0.0);
        if !p.is_finite() {
            return Err("the point would be outside the drawing");
        }
        *point = Point2::new(p.x, p.y);
        Ok(())
    };
    match params {
        OpParams::Circular { center, .. } => xy(center)?,
        OpParams::Slot { a, b, .. } | OpParams::TrochoidalSlot { a, b, .. } => {
            xy(a)?;
            xy(b)?;
        }
        OpParams::SlotUndercut(s) => {
            xy(&mut s.a)?;
            xy(&mut s.b)?;
            if vertical(delta) == Some(true) {
                s.bulge = -s.bulge;
            }
        }
        OpParams::Probe { .. } => return Err("the probe target and direction need setting again before this move"),
        // Two stations along the rotation axis, read from the work offset.
        OpParams::RotaryGuided { axial_window: Some(_), .. } => return Err("clear the axial window before this move, and set it again after"),
        OpParams::SinkerBurn(_) | OpParams::SinkerSideBurn(_) => return Err("the electrode position cannot follow this move"),
        OpParams::Trace { edge: Some(e), .. } if e.keep.is_some() => return Err("clear the picked ends of the edge before this move"),
        OpParams::Pocket { corner_relief, .. } | OpParams::Offset2D { corner_relief, .. }
        | OpParams::Adaptive2D { corner_relief, .. } if !corner_relief.overrides.is_empty() => {
            return Err("clear the individual corner reliefs before this move");
        }
        OpParams::WireContour(w) if w.tabs.as_ref().is_some_and(|t| !t.at.is_empty())
            || w.four_axis.as_ref().is_some_and(|f| !f.sync.is_empty()) => {
            return Err("clear the wire tabs and matching points before this move");
        }
        _ => {}
    }
    let tabs = match params {
        OpParams::WaterjetProfile(o) => o.tabs.as_ref(),
        OpParams::LaserProfile(o) => o.tabs.as_ref(),
        OpParams::PlasmaProfile(o) => o.tabs.as_ref(),
        _ => None,
    };
    if tabs.is_some_and(|t| t.carries_xy()) {
        return Err("clear the individual tab positions before this move");
    }
    // #8412: an action point starts a stretch that runs on in the direction
    // of the cut. A flip turns that direction on the part, so the stretch
    // would lie on the other side of the point.
    let actions = match params {
        OpParams::WaterjetProfile(o) => &mut o.rules.actions,
        OpParams::LaserProfile(o) => &mut o.rules.actions,
        OpParams::PlasmaProfile(o) => &mut o.rules.actions,
        _ => &mut Vec::new(),
    };
    if !actions.is_empty() && vertical(delta) == Some(true) {
        return Err("clear the action points before turning the part over");
    }
    for a in actions {
        xy(&mut a.at)?;
    }
    // The wire start belongs to the setup's threading hole.
    // Its exit, however, is an independent path pick.
    let wire = matches!(params, OpParams::WireContour(_));
    if let Some(picks) = params.path_picks_mut() {
        let start = picks.start.iter_mut().filter(|_| !wire);
        for pick in start.chain(&mut picks.exit).chain(&mut picks.tabs) {
            if let Some(z) = pick.z {
                let p = at(pick.xy, z);
                pick.xy = Point2::new(p.x, p.y);
                pick.z = Some(p.z);
            } else {
                xy(&mut pick.xy)?;
            }
        }
        if picks.refusal().is_some() {
            return Err("a start, exit or tab would be outside the drawing");
        }
    }
    Ok(())
}
