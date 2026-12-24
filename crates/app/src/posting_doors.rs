//! #8606: the refusals that only a post makes, for `verify`. The gate judges
//! the program; which file holds which setup, and the script that writes it,
//! are known at the post. So `verify` passed a program that the document's
//! own post then refused.
//!
//! The files are grouped as [`super::post_mounts_with`] and the
//! per-operation post group them, and each check is the one that they call.
//! A post that a caller names is not judged here: `verify` has none.
//! Provenance: our own post laws (#196, #1190, #1232).

use flecs_ecs::prelude::World;

use super::{member, program_mounts};
use crate::posting::{GateProblemKind as K, GateReport, agie, preview, script_of, serves, setup_change, verification_report, wcs_slot};

/// The post of a native job cannot hold several files.
pub(super) const AGIE_ONE_MOUNT: &str = "An Agie Wire EDM job requires a single mount and setup";

/// The program gate with what the document's own post refuses beyond it.
#[must_use]
pub fn verify_report(world: &World) -> GateReport {
    let mut gate = verification_report(world);
    for (kind, why) in problems(world) {
        gate.add_once(kind, why);
    }
    gate
}

fn problems(world: &World) -> Vec<(K, String)> {
    let per_op = crate::setup_post_options::in_force(world).per_op;
    let mut mounts = setup_change::split(world, program_mounts(world, true));
    if !per_op && mounts.len() > 1 && mounts.iter().any(|m| agie::is_native(&m.post)) {
        return vec![(K::ProgramPlan, AGIE_ONE_MOUNT.to_owned())];
    }
    if per_op {
        // One file for each operation: a setup is judged alone, and shares no offset.
        mounts = mounts
            .into_iter()
            .flat_map(|m| m.setups.clone().into_iter().map(move |s| crate::setup_mount::Mount { setups: vec![s], ..m.clone() }))
            .collect();
    }
    let ops = crate::active_program::active(world);
    let one = mounts.len() == 1;
    let mut out = Vec::new();
    for m in &mounts {
        // The native writer has its own checks and no script.
        if agie::is_native(&m.post) {
            continue;
        }
        let (label, cps) = match script_of(&m.post) {
            Ok(script) => script,
            Err(why) => {
                out.push((K::ProgramPlan, why));
                continue;
            }
        };
        let own: Vec<&str> = ops.iter().filter(|(_, e)| member(world, e, &m.setups)).map(|(n, _)| n.as_str()).collect();
        if let Err(why) = crate::lathe_voice::at_post(world, own.iter().copied(), &cps, Some(&label)) {
            out.push((K::PostServes, why));
            continue;
        }
        match serves::refusal(world, &m.setups, &own, &m.machine, &cps, Some(&label)) {
            Ok(why) => out.extend(why.map(|w| (K::PostServes, w))),
            Err(why) => out.push((K::ProgramPlan, why)),
        }
        // Over several files a post does not read the option (`post_each`).
        let indexed = one && preview::indexes(world, &cps, &m.post, m.setups.first().map(String::as_str), None);
        out.extend(wcs_slot::shared_word_problems_in(world, Some(&m.setups), indexed).into_iter().map(|w| (K::SharedOffsetWord, w)));
    }
    out
}
