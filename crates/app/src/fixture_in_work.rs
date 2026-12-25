//! Workholding that is drawn inside the part or inside the uncut stock of
//! its setup (#9034). Steel and material cannot share a place. A strap
//! that is drawn 7 mm down in the stock lies on top of it on the machine,
//! 7 mm higher than every fixture verdict of the setup read. So the post
//! is held by name, as `fixture_carried` holds it for the stock that a
//! setup takes over.
//!
//! Provenance: our own design, the counterpart of the #321 clause for a
//! setup's own block; the overlap test is `fixture_clash`'s. No vendor
//! material consulted.
//!
//! ## The laws here
//!
//! - **The block while it is whole.** The stock is judged only when
//!   nothing ahead of the setup cut it and the setup does not take over
//!   stock. A clamp on a face that an earlier operation cut stands inside
//!   the declared block and clear of the real material. A stock that is
//!   taken over is `fixture_carried`'s and `seat_check`'s.
//! - **The part always.** The finished part is material in every setup.
//!   Only a part that shares space with the setup's stock box is read: a
//!   reference body beside the job is not in the machine. A model that the
//!   user marked as raw stock only is no part (`stock_source`): a jaw may
//!   stand where an earlier setup cut the casting away.
//! - **Contact is by design** ([`PENETRATION_MM`]), and a known import
//!   error of one of the two bodies is an allowance on top of it.
//! - **An open mesh cannot say.** Where its box overlaps the other box, the
//!   gate names the pair as not judged. It is never read as clear.
//! - **Live, never in a stamp**, as every workholding law.

use flecs_ecs::prelude::{Entity, World};

use crate::fixture_clash::{PENETRATION_MM, Solid};
use crate::geometry::Triangle;
use crate::stock_sim::carry;
use crate::{fixture, model, model_fidelity, setup, setup_align, setup_stock, stock_source};

/// The phrase that every refusal of this clause carries.
pub const FIXTURE_IN_WORK: &str = "is drawn inside";
/// How the line about the pairs that nobody can judge starts.
pub const NOT_JUDGED: &str = "not checked for steel inside the work";
const NOT_JUDGED_WHY: &str = "one of the two is not a closed mesh; compare the model with the machine";

/// A body that the steel must stand clear of.
struct Work {
    /// "the part 'x'" or "the stock 'x'".
    what: String,
    tris: Vec<Triangle>,
    /// Its known import error, mm.
    chord: f64,
}

/// The known import error of `e`, mm: zero at full fidelity. An error that
/// nobody knows is no allowance: the body is read as it is drawn.
fn chord(world: &World, e: &Entity) -> f64 {
    model_fidelity::chord_of(world, e).filter(|c| *c < model_fidelity::UNKNOWN_MM).unwrap_or(0.0)
}

/// Is the block of setup `here` whole when `first`, its first operation,
/// starts? `before` is the setup that the program comes from. A block of
/// its own in the same hold keeps the cuts of that setup (#320, a clip).
fn block_is_whole(world: &World, first: &str, before: Option<&Option<String>>, here: Option<&str>) -> bool {
    let fresh = before.is_none_or(|from| matches!(carry::entry(world, from.as_deref(), here), Ok(carry::Entry::NewBlock)));
    fresh && !setup_stock::uses_carried_stock(world, here) && !crate::rest::cuts_ahead(world, first, here)
}

/// The parts and, when it is `whole`, the block that setup `here` holds.
fn work_of(world: &World, whole: bool, here: Option<&str>) -> Vec<Work> {
    let block = setup_stock::effective_stock_aabb(world, here);
    let in_block = |tris: &[Triangle]| {
        block.is_none_or(|b| {
            setup_align::bounds(tris.iter().flat_map(|t| [t.a, t.b, t.c])).is_some_and(|p| {
                p.min.x < b.max.x && b.min.x < p.max.x && p.min.y < b.max.y && b.min.y < p.max.y && p.min.z < b.max.z && b.min.z < p.max.z
            })
        })
    };
    let raw = stock_source::stock_only_model(world);
    let mut out: Vec<Work> = model::model_entities(world)
        .into_iter()
        .filter(|(_, e)| setup_align::is_part(world, e) && stock_source::judged(world, e, raw))
        .filter_map(|(name, e)| {
            let tris = setup_align::facets_in(world, &e, here)?;
            in_block(&tris).then(|| Work { what: format!("the part '{name}'"), tris, chord: chord(world, &e) })
        })
        .collect();
    if whole && let Some((e, tris)) = setup::stock_entity(world, here).and_then(|e| model::world_facets(world, &e).map(|t| (e, t))) {
        let name = setup::stock_entity_name(world, here);
        out.push(Work { what: format!("the stock '{name}'"), tris, chord: chord(world, &e) });
    }
    out
}

/// What the gate says about steel in the work.
#[derive(Debug, Default)]
pub struct InWork {
    /// One problem for each fixture that stands in the part or in the whole
    /// block of a setup that the program cuts in.
    pub problems: Vec<String>,
    /// The pairs that nobody can judge, in one line.
    pub not_judged: Option<String>,
}

/// The gate's clause.
#[must_use]
pub fn judge(world: &World) -> InWork {
    let mut out = Vec::new();
    let mut unread: Vec<String> = Vec::new();
    let mut seen: Vec<Option<String>> = Vec::new();
    for (name, e) in setup::operation_order(world) {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let here = setup::effective(world, op.setup.as_deref());
        if seen.contains(&here) {
            continue;
        }
        let steel = fixture::tagged(world, here.as_deref());
        let whole = !steel.is_empty() && block_is_whole(world, &name, seen.last(), here.as_deref());
        seen.push(here.clone());
        if steel.is_empty() {
            continue;
        }
        let work = work_of(world, whole, here.as_deref());
        let work: Vec<(&Work, Solid)> = work.iter().map(|w| (w, Solid::new(&w.tris))).collect();
        for (fname, fe) in steel {
            let Some(tris) = model::world_facets(world, &fe) else { continue };
            let (solid, own) = (Solid::new(&tris), chord(world, &fe));
            let setup = here.as_deref().map(|s| format!("setup '{s}': ")).unwrap_or_default();
            let mut hits: Vec<(&str, [f64; 3])> = Vec::new();
            for (w, body) in &work {
                let depth = PENETRATION_MM + w.chord + own;
                match body.clash(&solid, depth) {
                    Some(at) => hits.push((&w.what, at)),
                    None if body.unread(&solid, depth) => unread.push(format!("{setup}fixture '{fname}' against {}", w.what)),
                    None => {}
                }
            }
            let Some((_, at)) = hits.first() else { continue };
            let what: Vec<&str> = hits.iter().map(|h| h.0).collect();
            out.push(format!(
                "{setup}fixture '{fname}' {FIXTURE_IN_WORK} {} (near {:.2}, {:.2}, {:.2}) - on the machine it stands clear of the \
                 material, so the checks read it in the wrong place; move the fixture, or correct the model or the stock",
                what.join(" and "),
                at[0],
                at[1],
                at[2]
            ));
        }
    }
    let not_judged = (!unread.is_empty()).then(|| format!("{NOT_JUDGED}: {} - {NOT_JUDGED_WHY}", unread.join(", ")));
    InWork { problems: out, not_judged }
}
