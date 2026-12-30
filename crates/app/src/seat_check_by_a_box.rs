//! A block or a pair at an empty or a tilted vise that only the old sizes of an imported shape
//! hold (#9966, `seat_check_in_a_jaw`). The sizes say nothing of the real shape, so the box round
//! it is read.
//!
//! - **The hold stays where the box reaches the other steel** by more than [`TOL`]. The box is
//!   not the shape: it can hold a job that is right, as the old sizes did, and it lets no real
//!   overlap go.
//! - **The other steel** is each jaw, the bed and the screw housing of a vise, and each soft jaw.
//!   One with an imported shape is read by its own box too.
//! - **The box is in the own frame of the shape**, so a turned one is not read wider.
//! - **Only for a setup that the sizes hold.** For each other one `unread` says that nothing
//!   checked the two.
//!
//! Provenance: our own geometry over the box test of `seat_check_mod_jaw`.

use super::super::mod_jaw::Solid;
use super::super::{bed, jaw};
use super::{Drawn, InJaw, answers_for, as_its_box, depth_in};
use crate::geometry::Point3;
use crate::held_stock::{Range, TOL};
use crate::schema::Location;
use crate::vise::{ViseParams, ViseStyle};
use crate::vise_grip::around;

/// A block or a pair in steel by the box round an imported shape.
pub(super) struct Boxed<'a> {
    pub(super) found: InJaw,
    /// The vise that has the hold.
    pub(super) vise: &'a str,
    /// The one with the imported shape.
    pub(super) shape: &'a str,
}

/// What stays held of `let_go`, the pieces that only the old sizes of an imported shape hold:
/// each one that stands in steel by the box round the imported shape. Where none of them does,
/// each other piece of the setup that does: the setup was held, and it does not post with a
/// piece that can be in steel.
pub(super) fn by_the_boxes<'a>(drawn: &'a [Drawn], let_go: &[String]) -> Vec<Boxed<'a>> {
    let mut all: Vec<Boxed> = Vec::new();
    if let_go.is_empty() {
        return all;
    }
    for b in drawn.iter().filter(|d| d.is_block()) {
        let Some(new) = in_a_box(drawn, b) else { continue };
        // Of the two bars of a pair the deeper one.
        match all.iter_mut().find(|o| o.found.name == new.found.name) {
            Some(o) if new.found.deep > o.found.deep => *o = new,
            Some(_) => {}
            None => all.push(new),
        }
    }
    let (same, others): (Vec<Boxed>, Vec<Boxed>) = all.into_iter().partition(|b| let_go.contains(&b.found.name));
    if same.is_empty() { others } else { same }
}

/// Where the block or the bar `b` stands deepest in the steel of a vise or of a soft jaw, of
/// the pairs with an imported shape.
fn in_a_box<'a>(drawn: &'a [Drawn], b: &'a Drawn) -> Option<Boxed<'a>> {
    let block = b.solid()?;
    let mut deepest: Option<Boxed> = None;
    for o in drawn.iter().filter(|o| !o.is_block() && (b.reshaped || o.reshaped)) {
        let named = if o.is_soft_jaw() { format!("the soft jaw '{}'", o.name) } else { format!("the vise '{}'", o.name) };
        let steel: Vec<(f64, String)> = match &o.def.vise {
            _ if o.reshaped => o.solid().map(|s| (block.depth_in(&s), named)).into_iter().collect(),
            Some(p) => vise_steel(p, &o.at).iter().map(|(s, whose)| (block.depth_in(s), (*whose).to_owned())).collect(),
            None => as_its_box(b).and_then(|b| depth_in(&b, o)).map(|deep| (deep, named)).into_iter().collect(),
        };
        // The hold is on the vise that has the soft jaw, else on the nearest one.
        let at_it = |v: &&Drawn| if o.is_soft_jaw() { v.def.vise.is_some() && answers_for(drawn, v, o) } else { v.name == o.name };
        let off = |v: &Drawn| (v.at.pos.x - o.at.pos.x).hypot(v.at.pos.y - o.at.pos.y).hypot(v.at.pos.z - o.at.pos.z);
        let Some(vise) = drawn.iter().filter(at_it).min_by(|a, b| off(a).total_cmp(&off(b))) else { continue };
        for (deep, whose) in steel {
            if deep > TOL && deepest.as_ref().is_none_or(|d| deep > d.found.deep) {
                let found = InJaw { name: b.name.clone(), bar: b.bar, deep, whose };
                deepest = Some(Boxed { found, vise: &vise.name, shape: if o.reshaped { &o.name } else { &b.name } });
            }
        }
    }
    deepest
}

/// All the steel of the vise `p` at `at`, which has the shape of its sizes, as boxes.
fn vise_steel(p: &ViseParams, at: &Location) -> Vec<(Solid, &'static str)> {
    let along = around(0.0, p.width);
    let part = |across: Range, up: Range| Solid::new(at, Point3::new(along.0, across.0, up.0), Point3::new(along.1, across.1, up.1));
    let mut all: Vec<(Solid, &'static str)> = jaw::steel(p).iter().map(|j| (part(j.across, j.up), "a jaw")).collect();
    let [_, across, up] = bed::bed(p);
    all.push((part(across, up), "the bed of the vise"));
    if matches!(p.style, ViseStyle::Standard) {
        all.push((part((across.0, across.0 + p.housing_length), (0.0, p.housing_height)), "the screw housing of the vise"));
    }
    all
}
