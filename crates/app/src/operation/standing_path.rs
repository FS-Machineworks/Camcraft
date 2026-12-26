//! The paths of a setup against the stock that stands beside its own block
//! (#9175).
//!
//! A setup with "Its own stock" in the same hold is entered by a clip: inside
//! its block nothing stands above the block's top, and outside it the stock of
//! the setups before stands to its old height. The laws of generation read the
//! own block only. So a rapid beside the block could go into 40 mm of stock,
//! and the post said nothing.
//!
//! ## The laws here
//!
//! - **Read at each post**, against the paths as they are cached, so a path of
//!   an older file is read too. No stamp changes.
//! - **By columns, with the own cuts.** The operations of the setup cut the
//!   standing stock in program order, move by move, with the atom of the
//!   program sim. A move is judged against what the moves before it left.
//! - **A rapid** may take nothing away.
//! - **A feed** may take away stock up to the top that the operation (or the
//!   setup's own block) states. Stock above that is not in its plan.
//! - **The shank and the holder** may touch no column that stands.
//! - **What cannot be read is held by name**: a tilted tool that comes to a
//!   standing column, a rotary path below the top of the standing stock, and
//!   standing stock that no carry can give.
//!
//! Not judged here: turning operations and a stock that turning left (the
//! program sim names both as not judged), and jets, torches, wires and sinker
//! electrodes.
//!
//! Provenance: our own design (`docs/decisions/9175-standing-stock-path.md`)
//! over the column model of the program sim; no vendor material consulted.

use flecs_ecs::prelude::{Entity, World};

use crate::cl::{Move, MoveKind};
use crate::model;
use crate::stock_sim::carry::{Entry, Held, entry, walk};
use camcraft_tools::holder_profile::HolderBand;
use crate::stock_sim::{Backend, Cut, Dexel, OwnBlock, Planned, Rim, RimAtom, RimTool, cut_of, first_posed, plan_ops, stock_grid};

/// Two heights nearer than this are one height.
const TOL: f64 = 1e-3;

/// The way out that each refusal ends with.
const WAY_OUT: &str = "raise the clearance above that stock, let the setup take what the setup before it leaves, or make its own stock cover it";

/// The refusals of the program: at most one for each operation.
#[must_use]
pub fn problems(world: &World) -> Vec<String> {
    let Ok(ops) = crate::posting::program_ops(world) else {
        return Vec::new(); // program_ops' own refusal holds the post
    };
    let setup_of = |e: &Entity| crate::program_entry::effective_setup(world, e);
    let mut out = Vec::new();
    let mut start = 0;
    while start < ops.len() {
        let setup = setup_of(&ops[start].1);
        let end = ops[start..].iter().position(|(_, e)| setup_of(e) != setup).map_or(ops.len(), |n| start + n);
        if start > 0 || setup.is_some() {
            // The columns of the program sim, whichever engine the thread runs.
            crate::stock_sim::with_carry_engine(Backend::Column, || {
                of_setup(world, &ops[..start], &ops[start..end], setup.as_deref(), &mut out);
            });
        }
        start = end;
    }
    out
}

fn of_setup(world: &World, before: &[(String, Entity)], ops: &[(String, Entity)], setup: Option<&str>, out: &mut Vec<String>) {
    use crate::machine::Kind;
    if !matches!(crate::part_in_spindle::work_kind(world, setup), Kind::Mill | Kind::MillTurn) {
        return;
    }
    let Some((first, _)) = ops.first() else { return };
    let standing = match crate::rest::standing_stock(world, first, setup) {
        Ok(None) => return,
        Ok(Some(grid)) => grid,
        // The sim refuses the clip (a block from a model) or a cut before it.
        // What it cannot cut stands: more stock, never less.
        Err(why) => match uncut_where_unread(world, before, setup) {
            Ok(None) => return,
            Ok(Some(grid)) => grid,
            Err(also) => {
                out.push(format!("operation {first}: the stock that the setup before leaves beside this setup's own stock cannot be read ({why}; {also}) - {WAY_OUT}"));
                return;
            }
        },
    };
    let radius = ops.iter().filter_map(|(_, e)| tool_radius(world, e)).fold(f64::INFINITY, f64::min);
    let rim = own_block(world, setup, radius).and_then(|own| Rim::new(&standing, own, radius).map_err(|e| e.to_string()));
    let mut rim = match rim {
        Ok(Some(rim)) => rim,
        Ok(None) => return,
        Err(why) => {
            out.push(format!("operation {first}: the stock beside this setup's own stock cannot be judged ({why}) - {WAY_OUT}"));
            return;
        }
    };
    for (name, e) in ops {
        if let Some(why) = of_operation(world, name, e, setup, &mut rim) {
            out.push(format!("operation {name}: {why} - {WAY_OUT}"));
        }
    }
}

/// The own block of `setup`, seen from above.
fn own_block(world: &World, setup: Option<&str>, radius: f64) -> Result<OwnBlock, String> {
    use crate::geo2d::Point2;
    use crate::geometry::{Point3, transform_point};
    use crate::stock::StockShape;
    let e = crate::setup::stock_entity(world, setup).ok_or("the setup has no stock")?;
    let shape = model::stock_def_of(world, &e).ok_or("the stock lost its shape")?;
    let (shape, at) = crate::stock_follow::sim_frame(&shape, model::transform_of(world, &e).unwrap_or_default())?;
    let (x, y) = (at.pos.x, at.pos.y);
    let axis = transform_point(Point3::new(0.0, 0.0, 1.0), Point3::ZERO, at.rot);
    Ok(match shape {
        StockShape::Box { dx, dy, .. } => {
            OwnBlock::Box { lo: Point2::new(x - dx * 0.5, y - dy * 0.5), hi: Point2::new(x + dx * 0.5, y + dy * 0.5) }
        }
        StockShape::Cylinder { diameter, .. } if axis.z.abs() > 0.5 => OwnBlock::Round { center: Point2::new(x, y), radius: diameter * 0.5 },
        _ => OwnBlock::Grid(stock_grid(world, setup, radius)?),
    })
}

/// The atom of the program sim; `None` for an undercut, which cuts no column.
fn atom_of(p: &Planned) -> Option<RimAtom> {
    p.undercut.is_none().then_some(RimAtom { ball: p.ball, cone: p.cone, corner: p.corner, drill: p.drill })
}

fn tool_radius(world: &World, e: &Entity) -> Option<f64> {
    let op = model::operation_of(world, e)?;
    let tool = model::tool_of(world, &model::find_by_name(world, &op.tool)?)?;
    Some(tool.diameter * 0.5).filter(|r| r.is_finite() && *r > 0.0)
}

/// The stock before `setup`, for a clip or a cut that the program sim refuses.
/// `None` where nothing of it stands in `setup`, or where turning made it.
fn uncut_where_unread(world: &World, before: &[(String, Entity)], setup: Option<&str>) -> Result<Option<Dexel>, String> {
    let mut planned = Vec::new();
    for op in before {
        for p in plan_ops(world, std::slice::from_ref(op)).unwrap_or_default() {
            if p.lathe.is_some() {
                return Ok(None);
            }
            if p.rotary.is_none() && first_posed(&p.moves).is_none() {
                planned.push(p);
            }
        }
    }
    let (frame, held) = if planned.is_empty() {
        let names = crate::setup::names(world);
        let at = names.iter().position(|n| Some(n.as_str()) == setup);
        let Some(from) = at.and_then(|i| i.checked_sub(1)).map(|i| names[i].clone()) else { return Ok(None) };
        let radius = before.iter().filter_map(|(_, e)| tool_radius(world, e)).fold(f64::INFINITY, f64::min);
        let grid = stock_grid(world, Some(&from), radius)?;
        (Some(from), Held::Plain(crate::stock_sim::Stock::Column(grid)))
    } else {
        let walked = walk(world, &planned, Vec::new(), None, false)?;
        (walked.frame, walked.held)
    };
    match entry(world, frame.as_deref(), setup)? {
        Entry::Clip => held.into_tops().map(Some),
        Entry::Carry(_) | Entry::NewBlock => Ok(None),
    }
}

/// The first move of the operation that the standing stock refuses. The cuts
/// of the operation are in `rim` when this returns.
fn of_operation(world: &World, name: &str, e: &Entity, setup: Option<&str>, rim: &mut Rim) -> Option<String> {
    let op = model::operation_of(world, e)?;
    let probe = match cut_of(world, &op) {
        Cut::NotCounted => return None,
        Cut::Nothing => true,
        Cut::Counted => false,
    };
    let cache = model::toolpath_of(world, e)?;
    let (tool, body, _, neck) = match super::tool_gate::job_tool(world, &op) {
        Ok(t) => t,
        Err(why) => return Some(format!("its tool cannot be judged against the stock beside this setup's own stock ({why})")),
    };
    let geom = tool.geom();
    let stack = crate::tool_body::stack(&geom, body.as_ref()).with_neck(neck);
    let mut bands = stack.shank_bands(&geom);
    bands.extend(stack.bands.iter().copied());
    bands.retain(|b| b.len > 0.0 && b.r > 0.0);
    let planned = match plan_ops(world, &[(name.to_owned(), *e)]) {
        Ok(p) => p.into_iter().next(),
        Err(why) => return Some(format!("its cut cannot be judged against the stock beside this setup's own stock ({why})")),
    };
    if planned.as_ref().is_some_and(|p| p.lathe.is_some() || p.electrode.is_some()) {
        return None;
    }
    let moves = &cache.path.moves;
    if planned.as_ref().is_some_and(|p| p.rotary.is_some()) || moves.iter().any(|m| m.rotary.is_some()) {
        // The part turns, and the standing stock with it.
        let low = moves.iter().map(|m| m.from.z.min(m.to.z)).fold(f64::INFINITY, f64::min);
        return (low < rim.top() - TOL).then(|| {
            format!("a rotary path goes to {}, below the stock that the setup before leaves standing to {} beside this setup's own stock, and cannot be judged against it", z(low), z(rim.top()))
        });
    }
    if !cache.path.is_prismatic() {
        bands.push(HolderBand { above: 0.0, len: geom.flute_len.max(0.0), r: tool.diameter * 0.5 });
        return moves.iter().enumerate().find_map(|(i, m)| match rim.leans_into(m, &bands) {
            Ok(top) => top.map(|top| {
                format!("the tilted tool comes, in move {i} at {}, to stock that the setup before leaves standing to {} beside this setup's own stock, and cannot be judged against it", z(m.from.z.min(m.to.z)), z(top))
            }),
            Err(why) => Some(format!("move {i} cannot be judged against the stock beside this setup's own stock ({why})")),
        });
    }
    let tool = RimTool { atom: planned.as_ref().and_then(atom_of), radius: tool.diameter * 0.5, bands };
    let own_top = crate::setup_stock::effective_stock_aabb(world, setup).map_or(f64::NEG_INFINITY, |b| b.max.z);
    let stated = super::resolve_params_folded(world, setup, Some(&op.src), &op.params, None).ok().and_then(|hs| hs.face_top.or(hs.top));
    let plan_top = stated.map_or(own_top, |t| t.max(own_top));
    let mut found = None;
    for (i, m) in moves.iter().enumerate() {
        let hit = match rim.take(m, &tool) {
            Ok(hit) => hit,
            Err(why) => return found.or(Some(format!("move {i} cannot be judged against the stock beside this setup's own stock ({why})"))),
        };
        if found.is_some() {
            continue; // the cut still counts for the operations after it
        }
        found = said(i, m, hit.cut.filter(|_| !probe || m.kind == MoveKind::Rapid), hit.body, plan_top);
    }
    found
}

/// The refusal of one move: `cut` and `body` are the tops of the highest
/// column that the cutter, and the shank or holder, meet.
fn said(i: usize, m: &Move, cut: Option<f64>, body: Option<f64>, plan_top: f64) -> Option<String> {
    let low = z(m.from.z.min(m.to.z));
    let stands = |top: f64| format!("stock that the setup before leaves standing to {} beside this setup's own stock", z(top));
    match (cut, body) {
        (Some(top), _) if m.kind == MoveKind::Rapid => Some(format!("move {i} rapids at {low} into {}", stands(top))),
        (Some(top), _) if top > plan_top + TOL => {
            Some(format!("move {i} cuts at {low} into {}, above the top that the operation is planned from ({})", stands(top), z(plan_top)))
        }
        (_, Some(top)) => Some(format!("the shank or holder meets, in move {i} at {low}, {}", stands(top))),
        _ => None,
    }
}

/// A height as the refusals say it.
fn z(v: f64) -> String {
    format!("Z{}", (v * 1000.0).round() / 1000.0)
}
