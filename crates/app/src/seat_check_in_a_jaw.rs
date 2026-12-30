//! A block that stands in a jaw of a built-in vise which the seat check did not read (#10009,
//! `seat_check`): a vise with no stock in it, a tilted one, or one beside a stock that cannot
//! be read. On the machine the block stands against the jaw, nearer to the cut than it is
//! drawn, so the cutter can go into it.
//!
//! - **The same steel and the same words** as for a vise that holds the stock: the blocks are
//!   those of `soft::shims_between`, a plain jaw is read by `Shim::jaw` and soft jaws by
//!   `soft::out_of_place`. No stock is given, so no block carries anything here.
//! - **One time for each block**: a block that the seat has named in a jaw is not named again.
//! - **No seat is offered**, as there: no step moves the block out of the jaw, and a vise that
//!   goes up to the stock can go into the block.
//! - **In the frame of the vise**: each piece is read as it stands from the vise, so a tilted
//!   vise has the same rule as an upright one.
//! - **An imported shape has no sizes** (#9966), as at a mod vise jaw: a vise, a block or a
//!   soft jaw with another shape is not held by its old sizes. Where the box round its real
//!   shape reaches the other steel, the post says that nothing checked the two ([`unread`]).
//! - **It takes away its own sizes only**: a block and a soft jaw that have theirs are read
//!   against each other, also in a vise with an imported shape ([`in_a_soft_jaw`]).
//! - **Not read here**: parallels, and the jaws of a mod vise (#9966, #9984).
//!
//! Provenance: our own geometry over `seat_check_jaw`.

use std::sync::Arc;

use flecs_ecs::prelude::World;

use super::mod_jaw::boxes_meet;
use super::steel::is_reshaped;
use super::{Finding, Level, NOT_CHECKED, Steel, bed, finding, jaw::JawSteel, shims, soft};
use crate::accessory::Accessory;
use crate::geometry::{Aabb, Point3, Triangle, quat_conjugate, quat_mul, transform_inverse_point, transform_point};
use crate::held_stock::{Plan, TOL};
use crate::schema::{FixtureDef, Location};
use crate::vise_grip::around;
use crate::{fixture, model};

/// A vise, a block or a soft jaw, and where it stands in the setup.
#[derive(Clone)]
struct Drawn {
    name: String,
    def: FixtureDef,
    at: Location,
    /// Its real steel, in its own frame.
    mesh: Arc<[Triangle]>,
    /// Its sizes say nothing of that steel: a model was imported over it.
    reshaped: bool,
}

/// A block in a jaw: its name, what to say of it, and what to do.
struct InJaw {
    block: String,
    what: String,
    advice: String,
}

/// Name each block in a jaw of a vise of setup `declared`, whose stock is from `from`, where
/// the seat has not named it.
pub(super) fn judge(world: &World, declared: Option<&str>, from: &str, out: &mut Vec<Finding>) {
    let setup = declared.unwrap_or_default();
    let read = |d: &FixtureDef| d.vise.is_some() || matches!(d.accessory, Some(Accessory::Block { .. } | Accessory::SoftJaw { .. }));
    let drawn: Vec<Drawn> = fixture::tagged(world, declared)
        .into_iter()
        .filter_map(|(name, e)| {
            let def = fixture::def_of(world, &e).filter(read)?;
            let (at, mesh) = (model::transform_of(world, &e).unwrap_or_default(), model::facets_of(world, &e).unwrap_or_default());
            let reshaped = is_reshaped(world, &e, &def);
            Some(Drawn { name, def, at, mesh, reshaped })
        })
        .collect();
    // Only these are what their sizes say.
    let sized: Vec<Drawn> = drawn.iter().filter(|d| !d.reshaped).cloned().collect();
    for v in drawn.iter().filter(|d| d.def.vise.is_some()) {
        for found in held(&drawn, &sized, v) {
            let named = format!("the block '{}' stands ", found.block);
            if out.iter().any(|f| bed::is_hold_on(f, &v.name, setup) && f.what.contains(&named)) {
                continue;
            }
            // Two vises with imported shapes can be asked for the same soft jaw.
            if v.reshaped && out.iter().any(|f| f.level == Level::Hold && f.setup == setup && f.what.contains(&found.what)) {
                continue;
            }
            bed::say(out, (&v.name, setup, from), found.what, &found.advice, |_| true);
        }
        for b in drawn.iter().filter(|d| matches!(d.def.accessory, Some(Accessory::Block { .. }))) {
            let Some(shape) = unread(&drawn, &sized, v, b) else { continue };
            // The seat of a vise with the stock reads the sizes: its hold has said more.
            let named = format!("the block '{}' stands ", b.name);
            if out.iter().any(|f| bed::is_hold_on(f, &v.name, setup) && f.what.contains(&named)) {
                continue;
            }
            let what = format!(
                "it stands at the vise '{}', and '{}' has an imported shape: nothing checked if the two are in each other",
                v.name, shape.name
            );
            out.push(finding(&b.name, setup, from, Level::Unchecked, NOT_CHECKED, what));
        }
    }
}

/// The one with an imported shape, where the block `b` can be in the steel of the vise `v` or
/// of a soft jaw in it, and no sizes tell. It is read by the box round the real shape.
fn unread<'a>(drawn: &'a [Drawn], sized: &[Drawn], v: &'a Drawn, b: &'a Drawn) -> Option<&'a Drawn> {
    let room = |d: &Drawn| real_box(&v.at, d);
    let meet = |d: &Drawn| room(b).zip(room(d)).is_none_or(|(a, b)| boxes_meet(&a, &b));
    if v.reshaped && meet(v) {
        return Some(v);
    }
    if b.reshaped {
        // The box is asked for the jaws that have their sizes, not for the room between them.
        let Some(boxed) = as_its_box(b) else { return Some(b) };
        let mut all: Vec<Drawn> = sized.iter().filter(|d| !matches!(d.def.accessory, Some(Accessory::Block { .. }))).cloned().collect();
        all.push(boxed);
        if !held(drawn, &all, v).is_empty() {
            return Some(b);
        }
    }
    let jaws = drawn.iter().filter(|d| d.reshaped && matches!(d.def.accessory, Some(Accessory::SoftJaw { .. })));
    let at_it = |j: &Drawn| if v.reshaped { answers_for(drawn, v, j) } else { room(v).zip(room(j)).is_none_or(|(a, b)| boxes_meet(&a, &b)) };
    jaws.filter(|j| at_it(j)).find(|j| meet(j))
}

/// The blocks of `sized` that stand in steel at the vise `v`, as far as sizes tell.
fn held(drawn: &[Drawn], sized: &[Drawn], v: &Drawn) -> Vec<InJaw> {
    if v.reshaped { in_a_soft_jaw(drawn, sized, v) } else { in_a_jaw(sized, v) }
}

/// The blocks of `sized` in a soft jaw at the vise `v`, whose own sizes say nothing. A block is
/// named one time, in the soft jaw where it stands deepest.
fn in_a_soft_jaw(drawn: &[Drawn], sized: &[Drawn], v: &Drawn) -> Vec<InJaw> {
    let jaws: Vec<&Drawn> = sized.iter().filter(|j| answers_for(drawn, v, j)).collect();
    let deepest = |b: &Drawn| jaws.iter().filter_map(|j| Some((depth_in(b, j)?, *j))).max_by(|a, b| a.0.total_cmp(&b.0));
    let told = |b: &Drawn| {
        let (deep, j) = deepest(b)?;
        let what = format!("the block '{}' stands {deep:.3} mm in the soft jaw '{}'", b.name, j.name);
        Some(InJaw { block: b.name.clone(), what, advice: "stand the block between the jaws".to_owned() })
    };
    sized.iter().filter_map(told).collect()
}

/// Is the vise `v`, which has an imported shape, asked for the soft jaw `j`? Its old sizes can
/// miss a soft jaw that stands in its real shape. So it is asked for each one that no other
/// vise has between its jaws.
fn answers_for(drawn: &[Drawn], v: &Drawn, j: &Drawn) -> bool {
    let has = |o: &Drawn| {
        let steel = [seen_from(&o.at, j)];
        o.def.vise.as_ref().is_some_and(|p| !soft::in_the_jaws(&steel, &own_steel(o), p, &Plan::WORLD).is_empty())
    };
    matches!(j.def.accessory, Some(Accessory::SoftJaw { .. })) && (has(v) || !drawn.iter().any(has))
}

/// How deep the block `b` stands in the soft jaw `j`, mm, from the face of the jaw or the wall
/// of its nest; `None` for a touch. Only the sizes of the two are read, in the frame of the jaw.
fn depth_in(b: &Drawn, j: &Drawn) -> Option<f64> {
    let Some(Accessory::Block { length, width, height }) = b.def.accessory else { return None };
    let Some(Accessory::SoftJaw { width: wide, height: tall, thickness, .. }) = j.def.accessory else { return None };
    let (block, jaw, plan) = (seen_from(&j.at, b), seen_from(&j.at, j), Plan::WORLD);
    let foot = (around(0.0, length), around(0.0, width));
    let [along, _, up] = shims::block_spans(&block, foot, height, &plan);
    let face = soft::Soft::of(&jaw, true)?.open(along, up, &plan);
    let steel = JawSteel::of_soft((face, thickness), (0.0, tall));
    steel.past(steel.span(&block, foot, height, &plan, 0.0, around(0.0, wide))?)
}

/// The box round the real shape of `d` in the frame of a vise at `vise`; `None` for no shape.
fn real_box(vise: &Location, d: &Drawn) -> Option<Aabb> {
    let at = frame_in(vise, &d.at);
    let points = d.mesh.iter().flat_map(|t| [t.a, t.b, t.c]).map(|q| transform_point(q, at.pos, at.rot));
    Some(round(points)).filter(|b| b.min.x <= b.max.x)
}

/// The block `b` with the sizes of the box round its real shape; `None` for no shape.
fn as_its_box(b: &Drawn) -> Option<Drawn> {
    let own = real_box(&b.at, b)?;
    let (lo, hi) = (own.min, own.max);
    let foot = Point3::new(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y), lo.z);
    let mut out = b.clone();
    out.def.accessory = Some(Accessory::Block { length: hi.x - lo.x, width: hi.y - lo.y, height: hi.z - lo.z });
    out.at.pos = transform_point(foot, b.at.pos, b.at.rot);
    out.reshaped = false;
    Some(out)
}

/// The blocks of `drawn` that stand in a jaw of the vise `v`, or in a soft jaw between its jaws.
fn in_a_jaw(drawn: &[Drawn], v: &Drawn) -> Vec<InJaw> {
    let Some(p) = v.def.vise.as_ref() else { return Vec::new() };
    let steel: Vec<Steel> = drawn.iter().filter(|d| d.def.vise.is_none()).map(|d| seen_from(&v.at, d)).collect();
    let own = own_steel(v);
    let plan = Plan::WORLD;
    let jaws = soft::in_the_jaws(&steel, &own, p, &plan);
    let told = |t: &shims::Shim| {
        if !jaws.is_empty() {
            return soft::out_of_place(t, &own, p, &plan, &jaws);
        }
        let what = || format!("the block '{}' stands {:.3} mm in a jaw", t.steel.name, t.jaw);
        (t.jaw > TOL).then(|| (what(), "stand the block between the jaws".to_owned()))
    };
    let blocks = soft::shims_between(&steel, None, &own, p, &plan, &jaws);
    blocks.iter().filter_map(|t| told(t).map(|(what, advice)| InJaw { block: t.steel.name.clone(), what, advice })).collect()
}

/// The vise `v` in its own frame.
fn own_steel(v: &Drawn) -> Steel {
    Steel { name: v.name.clone(), def: v.def.clone(), at: Location::default(), solid: None, outline: None, mesh: None, reshaped: v.reshaped }
}

/// `d` as it stands in the frame of a vise at `vise`.
fn seen_from(vise: &Location, d: &Drawn) -> Steel {
    let at = frame_in(vise, &d.at);
    // Only a soft jaw is asked for its box: its frame is at its face, its body behind it.
    let solid = match d.def.accessory {
        Some(Accessory::SoftJaw { width, height, thickness, .. }) => Some(box_of(&at, [width, thickness, height])),
        _ => None,
    };
    Steel { name: d.name.clone(), def: d.def.clone(), at, solid, outline: None, mesh: None, reshaped: d.reshaped }
}

/// The frame `at` as it stands in the frame of a vise at `vise`.
fn frame_in(vise: &Location, at: &Location) -> Location {
    Location { pos: transform_inverse_point(at.pos, vise.pos, vise.rot), rot: quat_mul(quat_conjugate(vise.rot), at.rot) }
}

/// The box round a soft jaw of `width`, `thickness` and `height` that stands at `at`.
fn box_of(at: &Location, [width, thickness, height]: [f64; 3]) -> Aabb {
    round((0..8).map(|k| {
        let pick = |bit: i32, a: f64, b: f64| if k & bit == 0 { a } else { b };
        let corner = Point3::new(pick(1, -0.5, 0.5) * width, pick(2, 0.0, thickness), pick(4, 0.0, height));
        transform_point(corner, at.pos, at.rot)
    }))
}

/// The box round `points`; with none, its `min` is over its `max`.
fn round(points: impl Iterator<Item = Point3>) -> Aabb {
    let far = f64::INFINITY;
    let none = Aabb { min: Point3::new(far, far, far), max: Point3::new(-far, -far, -far) };
    points.fold(none, |b, q| Aabb {
        min: Point3::new(b.min.x.min(q.x), b.min.y.min(q.y), b.min.z.min(q.z)),
        max: Point3::new(b.max.x.max(q.x), b.max.y.max(q.y), b.max.z.max(q.z)),
    })
}
