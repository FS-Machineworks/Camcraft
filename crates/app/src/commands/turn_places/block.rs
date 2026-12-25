//! #8877: a setup that takes the block of the setup before it turns the block
//! with the part (`setup_relative::transform_between`), and a fixture stands
//! still. An operation on the stock of a fixture keeps its places, so it can
//! come to stand beside the block that it cuts: then the user is asked.
//! Provenance: our own fixture and setup frame laws.

use flecs_ecs::prelude::World;

use super::Frame;
use super::bodies::{naming_sources, stock_at};
use super::tag::turn_with_setup;
use crate::schema::{Location, Operation};
use crate::setup_align::{compose, inverse, stored};
use crate::setup_stock::{self, StockSource};
use crate::{setup, setup_relative};

/// How a setup holds the part after a change. A setup that is not in the list
/// holds it as it does now.
pub(in crate::commands) type Held = (String, Option<Location>);

/// How the block that a setup cuts stands there, against the block in the setup
/// that has it. A block of its own is not turned.
///
/// The walk is the one of `setup_stock::walk_carried_origin`, which reads only
/// the world as it is: a turn can also make a setup take the block, or leave it.
pub(super) fn turn_in(world: &World, declared: Option<&str>, next: &[Held]) -> Location {
    let held = |name: &str| next.iter().find(|(n, _)| n == name).map_or_else(|| stored(world, name), |(_, a)| *a);
    let Some(target) = setup::effective(world, declared) else { return Location::default() };
    let mut origin = target.clone();
    for _ in setup::names(world) {
        let Some(before) = setup_stock::previous(world, &origin) else { break };
        let carries = match setup_stock::stored(world, &origin) {
            Some(pick) => pick == StockSource::FromPrevious,
            None => setup_relative::relative_to(world, &origin).as_ref() == Some(&before) || !setup_relative::same(held(&before), held(&origin)),
        };
        if !carries {
            break;
        }
        origin = before;
    }
    compose(held(&target).unwrap_or_default(), inverse(held(&origin).unwrap_or_default()))
}

/// Whether a turn of the setups `turned` asks for a check of the operation, in
/// the step of the setup `name`. The step of the first one answers also for each
/// setup that stands still: it can take its block from one that turns.
pub(super) fn asks(world: &World, op: &Operation, name: &str, turned: &[Held]) -> bool {
    let declared = op.setup.as_deref();
    let first = turned.first().is_some_and(|(n, _)| n == name);
    let still = || !turned.iter().any(|(n, _)| setup::belongs(world, declared, n));
    (setup::belongs(world, declared, name) || first && still())
        && turns_under(world, op, turn_in(world, declared, &[]), turn_in(world, declared, turned))
}

/// Whether the block under the operation stood `before` in a different way than
/// `after`, while a fixture that the operation can cut stands still. With a part
/// in one of its two stocks too, the places can stay as well.
pub(super) fn turns_under(world: &World, op: &Operation, before: Location, after: Location) -> bool {
    !setup_relative::same(Some(before), Some(after))
        && Frame::of(world, op) == Frame::Setup
        && turn_with_setup(world, op).1
        && naming_sources(world, op).iter().any(|n| stock_at(world, n).is_some())
}
