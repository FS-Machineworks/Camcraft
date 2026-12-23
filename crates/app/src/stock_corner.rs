//! #8438: the box a stock corner is read from.
//!
//! A setup's own stock, and a carried stock that nothing has cut, is the
//! stock entity's box ([`crate::model::stock_world_aabb_for`]). A setup
//! that takes what an earlier setup leaves, after a cut, is the material
//! still standing, in that setup's frame (the frame the work zero is
//! stored in). A column whose top meets its floor is a skin of no
//! thickness, and a corner of that skin is not a stock corner. When the
//! sim cannot say what is left, the refusal is named and the raw block
//! is not used.
//!
//! Provenance: our own reading of the carried body (#317) and the stock
//! point (#771). No vendor material.

use flecs_ecs::prelude::World;

use crate::geometry::{Aabb, Point3};
use crate::setup_stock::StockSource;

/// A skin thinner than this is no material: the column top meets the floor.
const THICK_EPS: f64 = 1e-6;
/// How far a carried box may differ from the uncut block and still be "nothing cut".
const UNCUT_MM: f64 = 0.5;
/// A stored zero this close to the material is on it.
const ON_MM: f64 = 1e-3;

/// What a stock-corner read found.
#[derive(Clone, Debug)]
pub enum Read {
    /// The box to measure a corner from.
    Box(Aabb),
    /// The setup has no stock entity.
    NoStock,
    /// The sim cannot say what material is left. The text is the reason.
    Unknown(String),
}

/// The box a stock corner of `setup` is read from (`None` setup: the active one).
#[must_use]
pub fn read(world: &World, setup: Option<&str>) -> Read {
    let Some(name) = crate::setup::effective(world, setup) else {
        return raw_read(world, setup);
    };
    if crate::setup_stock::effective(world, &name) != Some(StockSource::FromPrevious) {
        return raw_read(world, Some(&name));
    }
    let body = match crate::stock_sim::incoming_body(world, &name) {
        Ok(b) => b,
        // An empty program has cut nothing. That is the raw block, not a
        // refusal: a real carry the sim will not walk still comes back by name.
        Err(why) if why.contains(crate::active_program::NO_OPERATIONS) => {
            return raw_read(world, Some(&name));
        }
        Err(why) => return Read::Unknown(why),
    };
    let material = match body.positive_bounds(THICK_EPS) {
        Ok(Some((lo, hi))) => Aabb { min: lo, max: hi },
        Ok(None) => return Read::Unknown(format!("no material reaches setup '{name}'")),
        Err(why) => return Read::Unknown(why),
    };
    if let Some((_, uncut, _)) = crate::setup_stock::carried_origin_stock(world, Some(&name))
        && same_box(&material, &uncut, UNCUT_MM)
    {
        return raw_read(world, Some(&name));
    }
    Read::Box(material)
}

fn raw_read(world: &World, setup: Option<&str>) -> Read {
    match crate::model::stock_world_aabb_for(world, setup) {
        Some(b) => Read::Box(b),
        None => Read::NoStock,
    }
}

/// The box, or `no_stock` when the setup has none. An unknown carry is
/// the sim's own words.
pub fn measure(world: &World, setup: Option<&str>, no_stock: &str) -> Result<Aabb, String> {
    match read(world, setup) {
        Read::Box(b) => Ok(b),
        Read::NoStock => Err(no_stock.to_string()),
        Read::Unknown(why) => Err(why),
    }
}

fn same_box(a: &Aabb, b: &Aabb, tol: f64) -> bool {
    [
        a.min.x - b.min.x,
        a.min.y - b.min.y,
        a.min.z - b.min.z,
        a.max.x - b.max.x,
        a.max.y - b.max.y,
        a.max.z - b.max.z,
    ]
    .iter()
    .all(|v| v.is_finite() && v.abs() <= tol)
}

/// Distance from `p` to the nearest point of `b` (0 when `p` is inside or on it).
fn gap(p: Point3, b: &Aabb) -> f64 {
    let dx = (b.min.x - p.x).max(p.x - b.max.x).max(0.0);
    let dy = (b.min.y - p.y).max(p.y - b.max.y).max(0.0);
    let dz = (b.min.z - p.z).max(p.z - b.max.z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// The Issues sentence when `name`'s stored work zero sits off the material
/// an earlier setup left. `found` is that setup's [`read`], so a caller that
/// already measured does not run the sim again. `None` for own stock, an
/// uncut block, a zero on the material, or a carry the sim will not measure.
#[must_use]
pub fn off_line(world: &World, name: &str, found: &Read) -> Option<String> {
    if crate::setup_stock::effective(world, name) != Some(StockSource::FromPrevious) {
        return None;
    }
    let Read::Box(b) = found else { return None };
    let pos = crate::setup::wcs_entity(world, Some(name))
        .and_then(|e| crate::model::transform_of(world, &e))
        .map(|l| l.pos)?;
    if ![pos.x, pos.y, pos.z].iter().all(|v| v.is_finite()) {
        return None;
    }
    let d = gap(pos, b);
    if !d.is_finite() || d <= ON_MM {
        return None;
    }
    Some(format!(
        "{name}: the work zero is {d:.2} mm off the material that is left"
    ))
}

/// The one-line box the Setups page shows for `found`.
#[must_use]
pub fn words_of(found: &Read, setup: Option<&str>) -> String {
    match found {
        Read::Box(b) => format_box(b),
        Read::NoStock => {
            let name = setup.unwrap_or("the setup");
            format!("setup '{name}' has no stock placed - place one on the Stock page")
        }
        Read::Unknown(why) => why.clone(),
    }
}

/// `min .. max` on X, Y and Z, one decimal, millimetres.
#[must_use]
pub fn format_box(b: &Aabb) -> String {
    format!(
        "box {:.1} .. {:.1} x {:.1} .. {:.1} x {:.1} .. {:.1}",
        b.min.x, b.max.x, b.min.y, b.max.y, b.min.z, b.max.z
    )
}
