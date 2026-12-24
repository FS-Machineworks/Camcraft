//! The STOCK section of a setup that takes over the stock (#8682). Its own copy does
//! not follow the block that it was copied from, so the copy is never printed.
//!
//! - **One frame.** Each size and place is in the frame of the setup of the sheet:
//!   the operator clamps by it, and PART ALIGNMENT says so.
//! - **One box, from one source.** What comes in (`setup_stock::incoming`), or the
//!   uncut block (`setup_stock::carried_origin_stock`) where that is not known, or
//!   where the simulation starts from the old copy (#8681).
//!
//! Provenance: our own text over `setup_stock`; machine-shop setup-sheet convention.

use flecs_ecs::prelude::World;

use super::mm;
use crate::geometry::{Point3, quat_rotate_point};
use crate::schema::Location;
use crate::stock::StockShape;
use crate::{active_program, model, setup, setup_align, setup_stock, stock_follow};

/// The lines for setup `name`; false when the carry is refused, and nothing is said.
pub(super) fn render(world: &World, name: &str, out: &mut String) -> bool {
    let Some((origin, raw, turn)) = setup_stock::carried_origin_stock(world, Some(name)) else { return false };
    let order = setup::names(world);
    let at = setup::rank(&order, Some(&origin));
    let cuts: Vec<usize> = active_program::active(world)
        .iter()
        .filter_map(|(_, e)| model::operation_of(world, e))
        .map(|op| setup::rank(&order, op.setup.as_deref()))
        .collect();
    // The program sim starts on the block of its first operation. After `origin`
    // that is an old copy.
    let from_block = cuts.iter().any(|r| *r <= at);
    // An empty setup between: the simulation passes its block by, so it is not named.
    let passed_by = from_block && !cuts.contains(&at);
    let incoming = setup_stock::incoming(world, name);
    if let Err(why) = &incoming {
        out.push_str(&format!("  incoming not known: {why}\n"));
    }
    match incoming {
        Ok(i) if from_block => {
            size(i.min, i.max, out);
            out.push_str(&format!("  incoming {}  volume {} mm3\n", ends(i.min, i.max), mm(i.volume)));
        }
        _ if passed_by => {}
        _ => {
            let (lo, hi) = ([raw.min.x, raw.min.y, raw.min.z], [raw.max.x, raw.max.y, raw.max.z]);
            size(lo, hi, out);
            out.push_str(&format!("  uncut    {}\n", ends(lo, hi)));
        }
    }
    if !passed_by {
        block(world, &origin, turn, out);
    }
    true
}

/// What the block was before any cut, and if its box is only the room that it takes.
fn block(world: &World, origin: &str, turn: Location, out: &mut String) {
    let Some(e) = setup::stock_entity(world, Some(origin)) else { return };
    let rot = setup_align::compose(turn, model::transform_of(world, &e).unwrap_or_default()).rot;
    let (what, square) = match model::stock_def_of(world, &e) {
        Some(StockShape::Cylinder { diameter, height }) => {
            let v = quat_rotate_point(rot, Point3::new(0.0, 0.0, 1.0));
            let along = [("X", v.x), ("Y", v.y), ("Z", v.z)].into_iter().find(|(_, c)| c.abs() > 1.0 - 1e-9);
            let lies = along.map_or_else(String::new, |(axis, _)| format!(" along {axis}"));
            (format!("a round bar, DIA {}  LENGTH {}{lies}", mm(diameter), mm(height)), along.is_some())
        }
        Some(StockShape::FromModel { source }) => (format!("from model '{source}'"), stock_follow::is_square(rot)),
        _ => ("a box".to_owned(), stock_follow::is_square(rot)),
    };
    out.push_str(&format!("  uncut it is the block of {origin}: {what}\n"));
    if !square {
        out.push_str("  the block leans in this setup: the box is the room that it takes, not its size\n");
    }
}

fn size(lo: [f64; 3], hi: [f64; 3], out: &mut String) {
    let d = |k: usize| near_zero(hi[k] - lo[k]);
    out.push_str(&format!("  box      X {}  Y {}  Z {}\n", d(0), d(1), d(2)));
}

fn ends(lo: [f64; 3], hi: [f64; 3]) -> String {
    let p = |v: [f64; 3]| v.map(near_zero).join(", ");
    format!("min ({})  max ({})", p(lo), p(hi))
}

/// A turn leaves its last digits: no "-0.000" on the sheet.
fn near_zero(v: f64) -> String {
    mm(if v.abs() < 5e-4 { 0.0 } else { v })
}
