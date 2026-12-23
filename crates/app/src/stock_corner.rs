//! #8438: the box a stock corner is read from.
//!
//! A setup's own stock, and a carried stock that nothing has cut, is the
//! stock entity's box ([`crate::model::stock_world_aabb_for`]). A setup
//! that takes what an earlier setup leaves, after a cut, is
//! [`crate::held_stock`] (`rough`, then [`crate::held_stock::Held::whole`]):
//! the material still standing, in that setup's frame (the frame the work
//! zero is stored in). A film thinner than [`crate::held_stock::TOL`] is
//! not material, and a corner of that film is not a stock corner. When the
//! sim cannot say what is left, the refusal is named and the raw block
//! is not used.
//!
//! `held` itself is the jaw fit: it refuses a body whose side faces are
//! known only to one grid cell. A stock corner is that body's box, so
//! this reader uses `rough`, which keeps the cell and still names a walk
//! the sim will not do.
//!
//! Provenance: our own reading of the carried body (#317), the stock
//! point (#771) and the held stock (#8305). No vendor material.

use flecs_ecs::prelude::World;

use crate::geometry::{Aabb, Point3};
use crate::held_stock::Held;
use crate::setup_stock::StockSource;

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
    let held = match carried(world, &name) {
        Ok(h) => h,
        Err(Stopped::Raw) => return raw_read(world, Some(&name)),
        Err(Stopped::Unknown(why)) => return Read::Unknown(why),
    };
    // Nothing in the program cut it, so the corner is the stock entity.
    if !held.cut() {
        return raw_read(world, Some(&name));
    }
    let material = match held.whole() {
        Ok(b) => b,
        Err(why) => return Read::Unknown(why),
    };
    // A cut that leaves the outer box is still that box: a hole does not
    // move the corner the operator touches.
    if let Some((_, uncut, _)) = crate::setup_stock::carried_origin_stock(world, Some(&name))
        && same_box(&material, &uncut, UNCUT_MM)
    {
        return raw_read(world, Some(&name));
    }
    Read::Box(material)
}

enum Stopped {
    /// An empty program has cut nothing. The raw block, not a refusal.
    Raw,
    /// The sim named why it will not say what is left.
    Unknown(String),
}

/// The stock `name` takes over. `rough` keeps a body known to one grid
/// cell; `held` would refuse it, and the corner would disappear.
fn carried(world: &World, name: &str) -> Result<Held, Stopped> {
    match crate::held_stock::rough(world, Some(name)) {
        Ok(Some(h)) => Ok(h),
        Ok(None) => Err(Stopped::Unknown(no_earlier(world, name))),
        // An empty program has cut nothing. A real carry the sim will
        // not walk still comes back by name.
        Err(why) if why.contains(crate::active_program::NO_OPERATIONS) => Err(Stopped::Raw),
        Err(why) => Err(Stopped::Unknown(why)),
    }
}

fn no_earlier(world: &World, name: &str) -> String {
    crate::setup_stock::carry_refusal(world, name)
        .unwrap_or_else(|| format!("'{name}' takes stock over, and no setup before it has a stock"))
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
