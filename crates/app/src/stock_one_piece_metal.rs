//! More answers to the question which setup the metal in a setup comes from (#9946). The first answer is the one of
//! `stock_one_piece`: the last cut of any kind. In doubt the post is held, so each answer here is a reading of its
//! own beside that one, and it can only add a row:
//!
//! - **The last step of the simulation** (`stock_sim::steps`). The simulation leaves a torch, a wire and a jet out,
//!   and a cut at the other copies of a pattern folder only. The body that it brings in is the one of the step.
//! - **The last cut on the same machine**, of any kind.
//!
//! Both are asked for the setups of one machine alone, as its program has them. The simulation gives no body past a
//! change of machine, and what was in a vise can still be there when the program comes back to it.
//!
//! In most programs all answers are one.
//! Provenance: our own rule.

use flecs_ecs::prelude::World;

use super::{Said, metal_in};
use crate::setup_mount::machine_of;
use crate::stock_sim::steps::{Step, operations, setups};

/// For each setup, the one that the metal in it is of.
pub(super) type Reading = Vec<Option<String>>;

/// Each reading that is another one than the one in `said`.
pub(super) fn others(world: &World, said: &[Said]) -> Vec<Reading> {
    let ops = operations(world);
    let machines: Vec<_> = said.iter().map(|s| machine_of(world, Some(&s.setup))).collect();
    let same: Reading = said.iter().map(|s| s.metal_of.clone()).collect();
    let (mut steps, mut cuts) = (same.clone(), same.clone());
    for first in (0..said.len()).filter(|i| machines.iter().position(|m| *m == machines[*i]) == Some(*i)) {
        let on: Vec<usize> = (0..said.len()).filter(|i| machines[*i] == machines[first]).collect();
        let names: Vec<String> = on.iter().map(|i| said[*i].setup.clone()).collect();
        let by_steps = by_the_steps(world, said, &ops, &on);
        for (at, i) in on.iter().enumerate() {
            let last = on[..at].iter().rposition(|j| !said[*j].cuts.is_empty());
            (steps[*i], cuts[*i]) = (by_steps[at].clone(), last.and_then(|last| metal_in(world, &names, last, at)));
        }
    }
    let mut out: Vec<Reading> = Vec::new();
    for mut reading in [steps, cuts] {
        // Only a cut goes through metal. A setup without one, that no cut takes metal from, keeps the answer of `said`.
        let from = reading.clone();
        for (i, s) in said.iter().enumerate().filter(|(_, s)| s.cuts.is_empty() && !from.contains(&Some(s.setup.clone()))) {
            reading[i].clone_from(&s.metal_of);
        }
        if reading != same && !out.contains(&reading) {
            out.push(reading);
        }
    }
    out
}

/// By the last step before each of the setups `on`, in a program of these setups only.
fn by_the_steps(world: &World, said: &[Said], ops: &[Step], on: &[usize]) -> Reading {
    let all: Vec<String> = said.iter().map(|s| s.setup.clone()).collect();
    let names: Vec<String> = on.iter().map(|i| all[*i].clone()).collect();
    let places = |of: &[String]| -> Vec<usize> {
        let its = ops.iter().filter(|op| op.setup.as_ref().is_some_and(|s| of.contains(s)));
        setups(its).into_iter().filter_map(|s| of.iter().position(|n| n == s)).collect()
    };
    let (steps, program) = (places(&names), places(&all));
    // A setup with all steps after it reads the block of the first setup, as the simulation does: of these setups, or
    // of the whole program.
    let late = |steps: &[usize], at: usize| !steps.is_empty() && steps.iter().all(|step| *step > at);
    let metal = |at: usize| {
        let first = (at > 0 && (late(&steps, at) || on[0] == 0 && late(&program, on[at]))).then_some(0);
        metal_in(world, &names, steps.iter().copied().take_while(|step| *step < at).last().or(first)?, at)
    };
    (0..on.len()).map(metal).collect()
}
