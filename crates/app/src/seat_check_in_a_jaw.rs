//! A block or a pair of parallels that stands in a jaw of a built-in vise which the seat check
//! did not read (#10009, #10057, `seat_check`): a vise with no stock in it, a tilted one, or
//! one beside a stock that cannot be read. On the machine the steel stands against the jaw,
//! nearer to the cut than it is drawn, so the cutter can go into it.
//!
//! - **The same steel and the same words** as for a vise that holds the stock: the blocks are
//!   those of `soft::shims_between`, a plain jaw is read by `Shim::jaw` and soft jaws by
//!   `soft::deepest`. No stock is given, so no block carries anything here.
//! - **Each bar of a pair is a block of its own** (#10057): one bar can be in the steel while
//!   the other is clear, and a bar can stand clear behind a jaw. The deeper one is said.
//! - **One time for each piece**: one that the seat has named in a jaw (`Finding::in_jaw`) is
//!   not named again.
//! - **No seat is offered**: no step takes the piece for sure out of the jaw, and a vise that
//!   goes up to the stock can go into it. A vise that is the only workholding and stands
//!   beside the stock offers none either (`bed::say`).
//! - **In the frame of the vise**: each piece is read as it stands from the vise, so a tilted
//!   vise has the same rule as an upright one.
//! - **An imported shape has no sizes** (#9966). In a setup with one vise whose shape is that of
//!   its sizes, and with soft jaws that have theirs and are found at its jaws ([`one_vise`]),
//!   a block or a pair with an imported shape is read by the box round its real shape. A hold by
//!   its old sizes goes away only where that box is clear of each other fixture, and no two
//!   fixtures of the setup stand in each other (`by_a_box`). Where nothing is held and the box is
//!   in a jaw, the post says that nothing checked the two ([`may_be_in`]).
//! - **In each other setup only the sizes are read**, also under an imported shape: a second
//!   vise or a mod vise, an imported vise or soft jaw, a soft jaw that is drawn short of its jaw
//!   or into it, or that not each rule finds, a shape that cannot be read. The drawing does not say
//!   there where a soft jaw stands on the machine, or a rule does not read it (#10234). The hold
//!   can be on a right job.
//! - **Not read here**: the jaws of a mod vise (#9966, #9984).
//!
//! Provenance: our own geometry over `seat_check_jaw`.

use std::sync::Arc;

use flecs_ecs::prelude::World;

use self::by_a_box::by_the_boxes;
use super::mod_jaw::Solid;
use super::steel::is_reshaped;
use super::{Finding, Level, NOT_CHECKED, Steel, bed, finding, jaw::JawSteel, shims, soft};
use crate::accessory::Accessory;
use crate::accessory::mesh::cuboid;
use crate::geometry::{Aabb, Point3, Triangle, quat_conjugate, quat_mul, transform_inverse_point, transform_point};
use crate::held_stock::{Plan, TOL};
use crate::schema::{FixtureDef, Location};
use crate::vise_grip::{self, around};
use crate::{fixture, model};

#[path = "seat_check_by_a_box.rs"]
mod by_a_box;

/// A vise, a block, a bar of a pair or a soft jaw, and where it stands in the setup.
#[derive(Clone)]
struct Drawn {
    name: String,
    def: FixtureDef,
    at: Location,
    /// Its real steel, in its own frame.
    mesh: Arc<[Triangle]>,
    /// Its sizes say nothing of that steel: a model was imported over it.
    reshaped: bool,
    /// It is one of the two bars of the parallels `name`, and `def` has that bar as a block. A
    /// pair with an imported shape is one piece, the two bars and the room between them.
    bar: bool,
}

/// A block or a pair in a jaw: how deep it stands there, and in which jaw.
struct InJaw {
    name: String,
    bar: bool,
    deep: f64,
    whose: String,
}

impl InJaw {
    /// "the block 'B' stands 11.000 mm in a jaw", and what to do.
    fn words(&self) -> (String, &'static str) {
        let (words, advice) = if self.bar {
            (format!("the parallels '{}' stand", self.name), soft::PAIR_ADVICE)
        } else {
            (format!("the block '{}' stands", self.name), soft::BLOCK_ADVICE)
        };
        (format!("{words} {:.3} mm in {}", self.deep, self.whose), advice)
    }
}

/// Name each block and each pair in a jaw of a vise of setup `declared`, whose stock is from
/// `from`, where the seat has not named it.
pub(super) fn judge(world: &World, declared: Option<&str>, from: &str, out: &mut Vec<Finding>) {
    let setup = declared.unwrap_or_default();
    let (drawn, by_size, others) = drawn_in(world, declared);
    let one = one_vise(&drawn, &others);
    // With one vise an imported block is not what its sizes say. In each other setup the sizes
    // are all that is read.
    let sized: Vec<Drawn> = if one { drawn.iter().filter(|d| !d.reshaped).cloned().collect() } else { by_size.clone() };
    for v in sized.iter().filter(|d| d.def.vise.is_some()) {
        let mut named: Vec<String> = out.iter().filter(|f| bed::is_hold_on(f, &v.name, setup)).flat_map(|f| f.in_jaw.clone()).collect();
        for found in in_a_jaw(&sized, v) {
            if named.contains(&found.name) {
                continue;
            }
            let (what, advice) = found.words();
            named.push(found.name);
            bed::say(out, (&v.name, setup, from), what, advice, |_| true);
        }
        if !one {
            continue;
        }
        // The pieces that only the old sizes of an imported shape hold.
        let let_go: Vec<String> = in_a_jaw(&by_size, v).into_iter().map(|f| f.name).filter(|n| !named.contains(n)).collect();
        let mut held = by_the_boxes(&drawn, &others, v, &let_go);
        held.retain(|b| !named.iter().any(|n| n == b.name));
        for b in held {
            named.push(b.name.to_owned());
            bed::say(out, (&v.name, setup, from), b.what, b.advice, |_| true);
        }
        for b in drawn.iter().filter(|b| b.reshaped) {
            if !named.contains(&b.name) && may_be_in(b, &sized, v) {
                let what = format!(
                    "it stands at the vise '{}', and '{}' has an imported shape: nothing checked if the two are in each other",
                    v.name, b.name
                );
                out.push(finding(&b.name, setup, from, Level::Unchecked, NOT_CHECKED, what));
            }
        }
    }
}

/// Is this a setup where the box round an imported block or pair is read in place of its old
/// sizes? It has one vise, and no jaw of a mod vise beside it. That vise and each soft jaw have
/// the shape of their sizes, and each fixture has a shape that can be read. Each soft jaw is found
/// by the two readers that `by_a_box` asks: by `soft::in_the_jaws` in the opening, and by
/// [`off_its_jaw`] against a jaw of the vise. One that is upside down has its frame on top. Where
/// that is not under the top of the jaw of the vise, only the second one knows it. In each other
/// setup the sizes stay the rule.
fn one_vise(drawn: &[Drawn], others: &[Drawn]) -> bool {
    let mut vises = drawn.iter().filter(|d| d.def.vise.is_some());
    let (Some(v), None) = (vises.next(), vises.next()) else { return false };
    let known = !drawn.iter().any(|d| d.reshaped && !d.is_block()) && !others.iter().any(|d| d.def.mod_jaw.is_some());
    let placed = drawn.iter().filter(|d| d.is_soft_jaw()).all(|j| in_the_opening(v, j) && off_its_jaw(v, j).is_some());
    known && placed && drawn.iter().chain(others).all(|d| d.solid().is_some())
}

/// Does the rule for known sizes ([`in_a_jaw`]) find the soft jaw `j` between the jaws of the vise `v`?
fn in_the_opening(v: &Drawn, j: &Drawn) -> bool {
    let Some(p) = v.def.vise.as_ref() else { return false };
    !soft::in_the_jaws(&[seen_from(&v.at, j)], &own_steel(v), p, &Plan::WORLD).is_empty()
}

/// How far the soft jaw `j` is drawn off its place against a jaw of the vise `v`, mm: the most of
/// its corners, across the vise. At its place its back is on the face of the jaw, and its body is
/// before it. `None` for more than [`TOL`], for one that is beside, over or under the jaw, and for
/// what is no soft jaw.
fn off_its_jaw(v: &Drawn, j: &Drawn) -> Option<f64> {
    let (Some(p), Some(Accessory::SoftJaw { width, height, thickness, .. })) = (&v.def.vise, &j.def.accessory) else { return None };
    let (at, faces) = (frame_in(&v.at, &j.at), vise_grip::jaws(p));
    let own = box_of(&at, [*width, *thickness, *height]);
    let share = |a: (f64, f64), b: (f64, f64)| a.1.min(b.1) - a.0.max(b.0) > TOL;
    if !share((own.min.x, own.max.x), around(0.0, p.width)) || !share((own.min.z, own.max.z), (0.0, vise_grip::jaw_reach(p))) {
        return None;
    }
    let off = |back: f64, front: f64| {
        let across = |k: i32, y: f64| {
            let corner = Point3::new(if k & 1 == 0 { -0.5 } else { 0.5 } * width, y, if k & 2 == 0 { 0.0 } else { *height });
            transform_point(corner, at.pos, at.rot).y
        };
        (0..4).flat_map(|k| [(across(k, *thickness) - back).abs(), (across(k, 0.0) - front).abs()]).fold(0.0, f64::max)
    };
    let off = off(faces.1, faces.1 - thickness).min(off(faces.0, faces.0 + thickness));
    (off <= TOL).then_some(off)
}

/// The vises, the blocks, the pairs and the soft jaws of setup `declared`: as they are, and
/// each one as its sizes say, also under an imported shape. Then each other fixture, as it is.
fn drawn_in(world: &World, declared: Option<&str>) -> (Vec<Drawn>, Vec<Drawn>, Vec<Drawn>) {
    let (mut drawn, mut by_size, mut others): (Vec<Drawn>, Vec<Drawn>, Vec<Drawn>) = (Vec::new(), Vec::new(), Vec::new());
    for (name, e) in fixture::tagged(world, declared) {
        let Some(def) = fixture::def_of(world, &e) else { continue };
        let read = matches!(def.accessory, Some(Accessory::Parallels { .. } | Accessory::Block { .. } | Accessory::SoftJaw { .. }));
        let (at, mesh) = (model::transform_of(world, &e).unwrap_or_default(), model::facets_of(world, &e).unwrap_or_default());
        if !read && def.vise.is_none() {
            others.push(Drawn { name, def, at, mesh, reshaped: false, bar: false });
            continue;
        }
        // Asked of the pair: a bar alone never has the mesh of the two.
        // With no shape at all, its sizes are what there is.
        let reshaped = !mesh.is_empty() && is_reshaped(world, &e, &def);
        let Some(ref pair @ Accessory::Parallels { height, thickness, length, spacing }) = def.accessory else {
            by_size.push(Drawn { name: name.clone(), def: def.clone(), at, mesh: mesh.clone(), reshaped: false, bar: false });
            drawn.push(Drawn { name, def, at, mesh, reshaped, bar: false });
            continue;
        };
        let as_block = |length, width, height| FixtureDef { accessory: Some(Accessory::Block { length, width, height }), ..def.clone() };
        let mut bars: Vec<Drawn> = Vec::new();
        for ([length, width, height], at) in bed::blocks_of(pair, &at) {
            let (lo, hi) = (Point3::new(-0.5 * length, -0.5 * width, 0.0), Point3::new(0.5 * length, 0.5 * width, height));
            // A pair with no shape has none for its bars.
            let mesh = if mesh.is_empty() { mesh.clone() } else { cuboid(lo, hi).into() };
            bars.push(Drawn { name: name.clone(), def: as_block(length, width, height), at, mesh, reshaped: false, bar: true });
        }
        by_size.extend(bars.iter().cloned());
        if reshaped {
            drawn.push(Drawn { name, def: as_block(length, spacing + 2.0 * thickness, height), at, mesh, reshaped, bar: true });
        } else {
            drawn.extend(bars);
        }
    }
    (drawn, by_size, others)
}

impl Drawn {
    fn is_block(&self) -> bool {
        matches!(self.def.accessory, Some(Accessory::Block { .. }))
    }

    fn is_soft_jaw(&self) -> bool {
        matches!(self.def.accessory, Some(Accessory::SoftJaw { .. }))
    }

    /// The box round its real shape, as it stands; `None` for no shape, and for one with a point
    /// that is so far away (1000 km) that the box cannot be computed with.
    fn solid(&self) -> Option<Solid> {
        let near = |p: Point3| [p.x, p.y, p.z].iter().all(|v| v.abs() < 1e9);
        real_box(&self.at, self).filter(|b| near(b.min) && near(b.max)).map(|b| Solid::new(&self.at, b.min, b.max))
    }
}

/// Can the imported block or pair `b` be in a jaw of the vise `v`, or in a soft jaw in it? No
/// sizes tell, so the box round it is read. It is asked for the jaws, not for the room between.
fn may_be_in(b: &Drawn, sized: &[Drawn], v: &Drawn) -> bool {
    let Some(boxed) = as_its_box(b) else { return true };
    let mut all: Vec<Drawn> = sized.iter().filter(|d| !d.is_block()).cloned().collect();
    all.push(boxed);
    !in_a_jaw(&all, v).is_empty()
}

/// Put `new` in `found`, or in the place of the one of its name that is less deep.
fn keep_deeper(found: &mut Vec<InJaw>, new: InJaw) {
    match found.iter_mut().find(|f| f.name == new.name) {
        Some(f) if new.deep > f.deep => *f = new,
        Some(_) => {}
        None => found.push(new),
    }
}

/// How deep the block or the bar `b` stands in the soft jaw `j`, mm, from the face of the jaw
/// or the wall of its nest, or from its back where that is nearer; `None` for a touch. Only the
/// sizes of the two are read, in the frame of the jaw.
fn depth_in(b: &Drawn, j: &Drawn) -> Option<f64> {
    let Some(Accessory::Block { length, width, height }) = b.def.accessory else { return None };
    let Some(Accessory::SoftJaw { width: wide, height: tall, thickness, .. }) = j.def.accessory else { return None };
    let (block, jaw, plan) = (seen_from(&j.at, b), seen_from(&j.at, j), Plan::WORLD);
    let foot = (around(0.0, length), around(0.0, width));
    let [along, _, up] = shims::block_spans(&block, foot, height, &plan);
    let face = soft::Soft::of(&jaw, true)?.open(along, up, &plan);
    let steel = JawSteel::of_soft((face, thickness), (0.0, tall));
    steel.out_of(steel.span(&block, foot, height, &plan, 0.0, around(0.0, wide))?)
}

/// The box round the real shape of `d` in the frame of a vise at `vise`; `None` for no shape.
fn real_box(vise: &Location, d: &Drawn) -> Option<Aabb> {
    let at = frame_in(vise, &d.at);
    let points = d.mesh.iter().flat_map(|t| [t.a, t.b, t.c]).map(|q| transform_point(q, at.pos, at.rot));
    Some(round(points)).filter(|b| b.min.x <= b.max.x)
}

/// The block or the pair `d` with the sizes of the box round its real shape: a pair is one block.
/// `None` for no shape, and for each other fixture.
fn as_its_box(d: &Drawn) -> Option<Drawn> {
    let Aabb { min: lo, max: hi } = real_box(&d.at, d).filter(|_| d.is_block())?;
    let mut out = d.clone();
    out.def.accessory = Some(Accessory::Block { length: hi.x - lo.x, width: hi.y - lo.y, height: hi.z - lo.z });
    // The frame of a block is under its middle.
    out.at.pos = transform_point(Point3::new(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y), lo.z), d.at.pos, d.at.rot);
    (out.reshaped, out.bar) = (false, false);
    Some(out)
}

/// The blocks and the pairs of `drawn` that stand in a jaw of the vise `v`, or in a soft jaw
/// between its jaws. Of the two bars of a pair the deeper one.
fn in_a_jaw(drawn: &[Drawn], v: &Drawn) -> Vec<InJaw> {
    let Some(p) = v.def.vise.as_ref() else { return Vec::new() };
    let steel: Vec<Steel> = drawn.iter().filter(|d| d.def.vise.is_none()).map(|d| seen_from(&v.at, d)).collect();
    let own = own_steel(v);
    let plan = Plan::WORLD;
    let jaws = soft::in_the_jaws(&steel, &own, p, &plan);
    let mut found: Vec<InJaw> = Vec::new();
    for t in soft::shims_between(&steel, None, &own, p, &plan, &jaws) {
        if jaws.is_empty() && t.jaw <= TOL {
            continue;
        }
        let name = &t.steel.name;
        let bar = drawn.iter().any(|d| d.bar && d.name == *name);
        // The seat says of a pair how far it reaches past the face of the jaw, also where that
        // is more than the thickness of its bar, and so does a soft jaw.
        let (deep, whose) = if jaws.is_empty() && !bar {
            (t.jaw, "a jaw".to_owned())
        } else {
            let (deep, whose, _) = soft::deepest(&t, &own, p, &plan, &jaws);
            (deep, whose)
        };
        if deep <= TOL {
            continue;
        }
        keep_deeper(&mut found, InJaw { name: name.clone(), bar, deep, whose });
    }
    found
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
