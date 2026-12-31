//! A block or a pair at an empty or a tilted vise that only the old sizes of an imported shape
//! hold (#9966, `seat_check_in_a_jaw`). The sizes say nothing of the real shape, so the box round
//! it is read. It is asked only for a setup of `one_vise`: one vise and its soft jaws, each with
//! the shape of its sizes, no mod vise, and no fixture whose shape cannot be read.
//!
//! - **The hold goes away only where the box meets no other fixture of the setup** by more than
//!   [`TOL`]: the vise, a soft jaw, a block, a pair, a plain fixture, and each other one. The old
//!   sizes held the job for the vise, and nothing else reads it after that.
//! - **What has its sizes is read as it is**: the jaws, the bed and the screw housing of the vise,
//!   a soft jaw with its nest, a block. Each other fixture is the box round it.
//!   A box is not the shape: it can hold a job that is right, as the old sizes did.
//! - **A soft jaw is read at two places**: as it is drawn, and where it stands on the machine
//!   when the box round it, in the frame of the vise, meets a jaw ([`against_the_jaw`]). It stands
//!   against that jaw, nearer to the cut, so a block that is clear of the drawn one can be in the
//!   real one.
//! - **The old rule is asked one more time**, with each imported piece as its box
//!   ([`by_the_old_rule`]): what it still holds stays held.
//! - **The box is in the own frame of the shape**, so a turned one is not read wider.
//! - **No two fixtures stand in each other** ([`in_each_other`]), also where none of them is a
//!   block or a pair: such a setup cannot be made on a machine.
//!
//! Provenance: our own geometry over the box test of `seat_check_mod_jaw`.

use super::super::mod_jaw::{Solid, boxes_meet};
use super::super::{bed, jaw};
use super::{Drawn, InJaw, as_its_box, depth_in, in_a_jaw, real_box};
use crate::geometry::{Aabb, Point3, quat_rotate_point};
use crate::held_stock::{Range, TOL};
use crate::schema::Location;
use crate::vise::{ViseParams, ViseStyle};
use crate::vise_grip::{self, around};

/// A fixture in the steel of another one, by the box round an imported shape.
pub(super) struct Boxed<'a> {
    pub(super) name: &'a str,
    /// "the block 'B' stands 5.000 mm in a jaw", with the way round, and what to do.
    pub(super) what: String,
    pub(super) advice: &'static str,
    deep: f64,
}

/// What to do with two fixtures that are in each other away from the jaws of a vise.
const APART: &str = "move the two fixtures apart";

/// What [`vise_steel`] calls a jaw.
const JAW: &str = "a jaw";

/// What stays held of `let_go`, the pieces that only the old sizes of an imported shape hold at
/// the vise `v`: each one that stands in another fixture. Where none of them does, each other
/// piece of the setup that does: the setup was held, and it does not post with a piece that can
/// be in steel. `others` are the fixtures that are no vise, no soft jaw, no block and no pair.
pub(super) fn by_the_boxes<'a>(drawn: &'a [Drawn], others: &'a [Drawn], v: &Drawn, let_go: &[String]) -> Vec<Boxed<'a>> {
    let mut all: Vec<Boxed> = Vec::new();
    if let_go.is_empty() {
        return all;
    }
    for b in drawn.iter().filter(|d| d.is_block()) {
        let Some(new) = in_a_box(drawn, others, v, b) else { continue };
        // Of the two bars of a pair the deeper one.
        match all.iter_mut().find(|o| o.name == new.name) {
            Some(o) if new.deep > o.deep => *o = new,
            Some(_) => {}
            None => all.push(new),
        }
    }
    for old in by_the_old_rule(drawn, v) {
        if !all.iter().any(|o| o.name == old.name) {
            all.push(old);
        }
    }
    all.extend(in_each_other(drawn, others, v));
    let (same, rest): (Vec<Boxed>, Vec<Boxed>) = all.into_iter().partition(|b| let_go.iter().any(|n| n == b.name));
    if same.is_empty() { rest } else { same }
}

/// What the rule for known sizes holds with the box of each imported piece in place of its old
/// sizes.
fn by_the_old_rule<'a>(drawn: &'a [Drawn], v: &Drawn) -> Vec<Boxed<'a>> {
    let boxed: Vec<Drawn> = drawn.iter().filter_map(|d| if d.reshaped { as_its_box(d) } else { Some(d.clone()) }).collect();
    let piece = |f: InJaw| drawn.iter().find(|d| d.name == f.name).map(|b| boxed_in(b, None, f.deep, f.whose));
    in_a_jaw(&boxed, v).into_iter().filter_map(piece).collect()
}

/// The fixtures that stand in another one, where none of the two is a block or a pair. Each two
/// are said one time.
fn in_each_other<'a>(drawn: &'a [Drawn], others: &'a [Drawn], v: &Drawn) -> Vec<Boxed<'a>> {
    let read: Vec<&Drawn> = drawn.iter().filter(|d| !d.is_block()).chain(others).collect();
    let mut all: Vec<Boxed> = Vec::new();
    for (i, first) in read.iter().enumerate() {
        for second in &read[i + 1..] {
            // The words name the vise as the steel.
            let (b, o) = if first.def.vise.is_some() { (*second, *first) } else { (*first, *second) };
            let (steel, other) = (steel_at(v, b, o), steel_at(v, o, b));
            let mut deep = steel.iter().flat_map(|s| other.iter().map(|t| s.depth_in(t))).fold(0.0, f64::max);
            if b.is_soft_jaw() && o.def.vise.is_some() {
                deep = deep.max(beside_the_jaws(o, b));
            }
            if deep > TOL {
                all.push(boxed_in(b, Some(o), deep, o.called()));
            }
        }
    }
    all
}

/// The steel of `d` for a look at `o`: [`steel_of`] it. A soft jaw is also at each place of
/// [`against_the_jaw`]; for the vise itself, only there.
fn steel_at(v: &Drawn, d: &Drawn, o: &Drawn) -> Vec<Solid> {
    if !d.is_soft_jaw() {
        return steel_of(d);
    }
    let there: Vec<Solid> = against_the_jaw(v, d).iter().filter_map(Drawn::solid).collect();
    if there.is_empty() || o.def.vise.is_none() { d.solid().into_iter().chain(there).collect() } else { there }
}

/// How deep the soft jaw `j`, as it is drawn, stands in the steel of the vise `v` that is no jaw.
/// Behind the moving jaw it can touch that jaw and be in the screw housing. Against the face of
/// the jaw it is clear of the two, but it is not drawn to stand there.
fn beside_the_jaws(v: &Drawn, j: &Drawn) -> f64 {
    let Some((p, own)) = v.def.vise.as_ref().zip(j.solid()) else { return 0.0 };
    vise_steel(p, &v.at).iter().filter(|(_, whose)| *whose != JAW).map(|(s, _)| own.depth_in(s)).fold(0.0, f64::max)
}

/// The steel of `d` as it is drawn: the parts of the vise, else the box round it.
fn steel_of(d: &Drawn) -> Vec<Solid> {
    match &d.def.vise {
        Some(p) => vise_steel(p, &d.at).into_iter().map(|(s, _)| s).collect(),
        None => d.solid().into_iter().collect(),
    }
}

/// `b` stands `deep` in `whose`, the steel of `o`. Only a block or a pair has an imported shape here.
fn boxed_in<'a>(b: &'a Drawn, o: Option<&Drawn>, deep: f64, whose: String) -> Boxed<'a> {
    let (mut what, advice) = if b.is_block() {
        InJaw { name: b.name.clone(), bar: b.bar, deep, whose }.words()
    } else {
        (format!("{} stands {deep:.3} mm in {whose}", b.called()), APART)
    };
    let shapes: Vec<&Drawn> = o.into_iter().chain([b]).filter(|d| d.reshaped).collect();
    let ways = "move the piece, or import the shape as it stands clear";
    match shapes[..] {
        [] => {}
        [d] => what.push_str(&format!(" ('{}' has an imported shape, and the depth is that of a box round it: {ways})", d.name)),
        _ => {
            let names: Vec<String> = shapes.iter().map(|d| format!("'{}'", d.name)).collect();
            what.push_str(&format!(" ({} have imported shapes, and the depth is that of the boxes round them: {ways})", names.join(" and ")));
        }
    }
    let at_a_vise = o.is_none_or(|o| o.def.vise.is_some() || o.is_soft_jaw());
    Boxed { name: &b.name, what, advice: if at_a_vise { advice } else { APART }, deep }
}

/// Where the block or the bar `b` stands deepest in another fixture of the setup.
fn in_a_box<'a>(drawn: &'a [Drawn], others: &'a [Drawn], v: &Drawn, b: &'a Drawn) -> Option<Boxed<'a>> {
    let (block, boxed) = (b.solid()?, as_its_box(b)?);
    let mut deepest: Option<Boxed> = None;
    for o in drawn.iter().chain(others).filter(|o| o.name != b.name) {
        let mut steel: Vec<(f64, String)> = Vec::new();
        match &o.def.vise {
            Some(p) => steel.extend(vise_steel(p, &o.at).iter().map(|(s, whose)| (block.depth_in(s), (*whose).to_owned()))),
            None if o.is_soft_jaw() => {
                let mut places = against_the_jaw(v, o);
                places.push(o.clone());
                steel.extend(places.iter().filter_map(|j| Some((depth_in(&boxed, j)?, o.called()))));
            }
            None => steel.extend(o.solid().map(|s| (block.depth_in(&s), o.called()))),
        }
        for (deep, whose) in steel {
            if deep > TOL && deepest.as_ref().is_none_or(|d| deep > d.deep) {
                deepest = Some(boxed_in(b, Some(o), deep, whose));
            }
        }
    }
    deepest
}

/// Where the soft jaw `j` can stand on the machine at the vise `v`: with its back against the face
/// of each jaw that the box round it, in the frame of the vise, meets. The way there is across the
/// vise. That box is larger than a soft jaw that is not square to the vise, so this can be one
/// place more than it has. Each place must be clear, so one more can only keep a hold.
fn against_the_jaw(v: &Drawn, j: &Drawn) -> Vec<Drawn> {
    let Some((p, own)) = v.def.vise.as_ref().zip(real_box(&v.at, j)) else { return Vec::new() };
    let faces = vise_grip::jaws(p);
    let mut all = Vec::new();
    for plus in [true, false] {
        let in_it = |s: &jaw::JawSteel| {
            let (min, max) = (Point3::new(-0.5 * p.width, s.across.0, s.up.0), Point3::new(0.5 * p.width, s.across.1, s.up.1));
            s.plus == plus && boxes_meet(&own, &Aabb { min, max })
        };
        if !jaw::steel(p).iter().any(in_it) {
            continue;
        }
        let way = if plus { faces.1 - own.max.y } else { faces.0 - own.min.y };
        let way = quat_rotate_point(v.at.rot, Point3::new(0.0, way, 0.0));
        let mut there = j.clone();
        there.at.pos = Point3::new(j.at.pos.x + way.x, j.at.pos.y + way.y, j.at.pos.z + way.z);
        all.push(there);
    }
    all
}

/// All the steel of the vise `p` at `at`, which has the shape of its sizes, as boxes. What
/// stands on the bed goes down through it: a thin plate on the seam of the two is in one box.
fn vise_steel(p: &ViseParams, at: &Location) -> Vec<(Solid, &'static str)> {
    let along = around(0.0, p.width);
    let part = |across: Range, up: Range| Solid::new(at, Point3::new(along.0, across.0, up.0), Point3::new(along.1, across.1, up.1));
    let [_, across, up] = bed::bed(p);
    let mut parts: Vec<(Range, Range, &'static str)> = jaw::steel(p).iter().map(|j| (j.across, j.up, JAW)).collect();
    if matches!(p.style, ViseStyle::Standard) {
        parts.push(((across.0, across.0 + p.housing_length), (0.0, p.housing_height), "the screw housing of the vise"));
    }
    let mut all = vec![(part(across, up), "the bed of the vise")];
    for (wide, tall, whose) in parts {
        all.push((part(wide, tall), whose));
        let on_the_bed = (wide.0.max(across.0), wide.1.min(across.1));
        if on_the_bed.1 > on_the_bed.0 {
            all.push((part(on_the_bed, (up.0, tall.1)), whose));
        }
    }
    all
}

impl Drawn {
    /// What it is and its name, in words. What has no sizes here is read by the box round it.
    fn called(&self) -> String {
        let word = if self.def.vise.is_some() {
            "the vise"
        } else if self.is_soft_jaw() {
            "the soft jaw"
        } else if self.bar {
            "the parallels"
        } else if self.is_block() {
            "the block"
        } else {
            "the box round the fixture"
        };
        format!("{word} '{}'", self.name)
    }
}
