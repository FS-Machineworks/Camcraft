//! The setups that the stock passes on its way into a setup (#8770).
//!
//! The program sim and the rest go from operation to operation, so a setup
//! with no operation was in neither. Two such setups state the stock that a
//! later one stands on:
//!
//! - **The setup that an old copy was made from.** A setup that takes what the
//!   one before it leaves holds a copy of that block. When the copy is old, the
//!   stock starts on the real block.
//! - **A setup with a block of its own**, set by the user, between two others.
//!   The stock passes through it when that block is not the one that the
//!   program holds.
//!
//! In each other case the way is the one step that it was, so the paths, the
//! stamps and the verdicts of such a document stay.
//! Provenance: our own design; plain re-clamp practice.

#[path = "stock_sim_old_copy.rs"]
mod old_copy;

use flecs_ecs::prelude::World;

use crate::setup_stock::{self, StockSource};

/// The setups that the stock enters after `frame`, in order; the last one is
/// `to`. With no `frame` the program starts: the first one is the setup whose
/// block it starts on.
pub(crate) fn route(world: &World, frame: Option<&str>, to: Option<&str>) -> Vec<Option<String>> {
    let Some(name) = to else { return vec![None] };
    let mut way = vec![name.to_owned()];
    let mut reached = false;
    while !reached && setup_stock::uses_carried_stock(world, Some(&way[0])) {
        let Some(before) = setup_stock::previous(world, &way[0]) else { break };
        reached = frame == Some(before.as_str());
        if !reached {
            way.insert(0, before);
        }
    }
    let kept = way.len() > 1
        && match frame {
            None => old_copy::is_old(world, to),
            Some(from) => {
                let own_block_between = !reached && comes_after(world, from, &way[0]) && old_copy::own_other_block(world, from, &way[0]);
                own_block_between || (setup_stock::between(world, from, name) == StockSource::Own && old_copy::is_old(world, to))
            }
        };
    if kept { way.into_iter().map(Some).collect() } else { vec![Some(name.to_owned())] }
}

fn comes_after(world: &World, first: &str, second: &str) -> bool {
    let names = crate::setup::names(world);
    let at = |name: &str| names.iter().position(|n| n == name);
    at(first).zip(at(second)).is_some_and(|(a, b)| a < b)
}
