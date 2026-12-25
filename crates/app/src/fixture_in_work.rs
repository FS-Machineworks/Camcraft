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
//! - **The program that posts.** Only its operations count
//!   (`active_program`): a suppressed one cuts nothing, and a setup with no
//!   other operation is not judged. A probe cuts nothing either.
//! - **The block while it is whole.** The stock holds the post until the
//!   first operation of the hold that can cut. After it, a clamp on a cut
//!   face stands inside the declared block and clear of the real material,
//!   so steel in the block of a later setup of that hold is named as not
//!   judged: never refused, never silent. A stock that is taken over is
//!   `fixture_carried`'s and `seat_check`'s.
//! - **The part always.** The finished part is material in every setup.
//!   Only a part that shares space with the setup's stock box is read: a
//!   reference body beside the job is not in the machine. A model that the
//!   user marked as raw stock only is no part (`stock_source`): a jaw may
//!   stand where an earlier setup cut the casting away.
//! - **Contact is by design** ([`PENETRATION_MM`]), and a known import
//!   error of one of the two bodies is an allowance on top of it, as is the
//!   chord error of a fixture that we draw from a profile. A built-in chuck
//!   gets no allowance: it is read with its round faces clear of the work
//!   and closed on the true bar (`accessory::chuck::open_shells`), because
//!   the flats that we draw are not steel in the work.
//! - **An open mesh cannot say.** Where its box overlaps the other box, the
//!   gate names the pair as not judged. It is never read as clear.
//! - **Live, never in a stamp**, as every workholding law.

use flecs_ecs::prelude::{Entity, World};

use crate::accessory::chuck;
use crate::fixture_clash::{PENETRATION_MM, Solid, place};
use crate::geometry::Triangle;
use crate::schema::Operation;
use crate::stock::StockShape;
use crate::stock_sim::{carry, route::route};
use crate::tools::ToolKind;
use crate::{active_program, fixture, model, model_fidelity, setup, setup_align, setup_stock, stock_source};

/// The phrase that every refusal of this clause carries.
pub const FIXTURE_IN_WORK: &str = "is drawn inside";
/// How each line about the pairs that nobody can judge starts.
pub const NOT_JUDGED: &str = "not checked for steel inside the work";
const OPEN_MESH_WHY: &str = "one of the two is not a closed mesh; compare the model with the machine";
/// Why steel in a block that an earlier setup of the hold cut is not judged.
pub const CUT_STOCK_WHY: &str = "an earlier setup can have cut that stock, and the fixture is not compared with what is left; \
                                 make sure that the fixture stands where the stock is cut away";

/// A body that the steel must stand clear of.
struct Work {
    /// "the part 'x'" or "the stock 'x'".
    what: String,
    tris: Vec<Triangle>,
    /// Its known import error, mm.
    chord: f64,
    /// A block that the program can have cut before this setup.
    cut: bool,
}

/// The known import error of `e`, mm: zero at full fidelity. An error that
/// nobody knows is no allowance: the body is read as it is drawn.
fn chord(world: &World, e: &Entity) -> f64 {
    model_fidelity::chord_of(world, e).filter(|c| *c < model_fidelity::UNKNOWN_MM).unwrap_or(0.0)
}

/// The steel of fixture `e` in the frame of its setup. A built-in chuck is
/// read with its round faces clear of the work that it closes on.
fn steel_of(world: &World, e: &Entity, bar: Option<f64>) -> Option<Vec<Triangle>> {
    let open = fixture::def_of(world, e).and_then(|d| d.accessory).and_then(|a| chuck::open_shells(&a, bar));
    match open.zip(model::transform_of(world, e)) {
        Some((tris, at)) => Some(tris.into_iter().map(|t| place(t, at)).collect()),
        None => model::world_facets(world, e).map(|t| t.to_vec()),
    }
}

/// The diameter of the bar that setup `here` stands on, when it is one.
fn bar_of(world: &World, here: Option<&str>) -> Option<f64> {
    match model::stock_def_of(world, &setup_stock::effective_stock_entity(world, here)?)? {
        StockShape::Cylinder { diameter, .. } => Some(diameter),
        _ => None,
    }
}

/// Can `op` take material off the stock? All but a probe can, whatever its
/// path says: a path that is missing or old is no proof that it does not.
fn can_cut(world: &World, op: &Operation) -> bool {
    let tool = model::find_by_name(world, &op.tool).and_then(|t| model::tool_of(world, &t));
    tool.is_none_or(|t| t.kind != ToolKind::Probe)
}

/// The setups of the program that posts, in order, each with "can one of
/// its operations cut?".
fn setups_of(world: &World) -> Vec<(Option<String>, bool)> {
    let mut out: Vec<(Option<String>, bool)> = Vec::new();
    for (_, e) in active_program::active(world) {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let (here, cuts) = (setup::effective(world, op.setup.as_deref()), can_cut(world, &op));
        match out.last_mut() {
            Some(last) if last.0 == here => last.1 |= cuts,
            _ => out.push((here, cuts)),
        }
    }
    out
}

/// Can the stock be cut when the program comes into `to` from `from`, where
/// it was `cut` or not? A clip in the same hold keeps the cuts (#320) and a
/// new block has none. A body that is carried need not be the block that a
/// later setup declares, so it counts as cut.
fn cut_on_entry(world: &World, from: Option<&str>, to: Option<&str>, mut cut: bool) -> bool {
    let mut frame = from.map(str::to_owned);
    for next in route(world, from, to) {
        cut = match carry::entry(world, frame.as_deref(), next.as_deref()) {
            Ok(carry::Entry::Clip) => cut,
            Ok(carry::Entry::NewBlock) => false,
            Ok(carry::Entry::Carry(_)) | Err(_) => true,
        };
        frame = next;
    }
    cut
}

/// The parts that setup `here` holds and its own block, which the program
/// can have `cut` before.
fn work_of(world: &World, cut: bool, here: Option<&str>) -> Vec<Work> {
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
            in_block(&tris).then(|| Work { what: format!("the part '{name}'"), tris, chord: chord(world, &e), cut: false })
        })
        .collect();
    if !setup_stock::uses_carried_stock(world, here)
        && let Some((e, tris)) = setup::stock_entity(world, here).and_then(|e| model::world_facets(world, &e).map(|t| (e, t)))
    {
        let name = setup::stock_entity_name(world, here);
        out.push(Work { what: format!("the stock '{name}'"), tris, chord: chord(world, &e), cut });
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
    let (mut open, mut in_cut) = (Vec::new(), Vec::new());
    let mut cut = false;
    let mut before: Option<Option<String>> = None;
    for (here, cuts) in setups_of(world) {
        if let Some(from) = &before {
            cut = cut_on_entry(world, from.as_deref(), here.as_deref(), cut);
        }
        let cut_before = cut;
        cut |= cuts;
        before = Some(here.clone());
        let steel = fixture::tagged(world, here.as_deref());
        if steel.is_empty() {
            continue;
        }
        let work = work_of(world, cut_before, here.as_deref());
        let work: Vec<(&Work, Solid)> = work.iter().map(|w| (w, Solid::new(&w.tris))).collect();
        let bar = bar_of(world, here.as_deref());
        for (fname, fe) in steel {
            let Some(tris) = steel_of(world, &fe, bar) else { continue };
            // An imported mesh has the first error, a drawn profile the second.
            let own = chord(world, &fe) + fixture::profile_collision_chord_error(world, &fe);
            let solid = Solid::new(&tris);
            let setup = here.as_deref().map(|s| format!("setup '{s}': ")).unwrap_or_default();
            let mut hits: Vec<(&str, [f64; 3])> = Vec::new();
            for (w, body) in &work {
                let depth = PENETRATION_MM + w.chord + own;
                let pair = || format!("{setup}fixture '{fname}' against {}", w.what);
                match body.clash(&solid, depth) {
                    Some(_) if w.cut => in_cut.push(pair()),
                    Some(at) => hits.push((&w.what, at)),
                    None if body.unread(&solid, depth) => open.push(pair()),
                    None => {}
                }
            }
            let Some((_, at)) = hits.first() else { continue };
            let what: Vec<&str> = hits.iter().map(|h| h.0).collect();
            out.push(format!(
                "{setup}fixture '{fname}' {FIXTURE_IN_WORK} {} (near {:.2}, {:.2}, {:.2}) - on the machine it stands clear of the \
                 material, so the checks read it in the wrong place; move the fixture, or correct its size, the model or the stock",
                what.join(" and "),
                at[0],
                at[1],
                at[2]
            ));
        }
    }
    let said: Vec<String> = [(open, OPEN_MESH_WHY), (in_cut, CUT_STOCK_WHY)]
        .into_iter()
        .filter(|(pairs, _)| !pairs.is_empty())
        .map(|(pairs, why)| format!("{NOT_JUDGED}: {} - {why}", pairs.join(", ")))
        .collect();
    InWork { problems: out, not_judged: (!said.is_empty()).then(|| said.join("; ")) }
}
