//! #5859: a refused post with its findings next to its words. The engine
//! gives each warning that holds the post with its data, and the program
//! gate names the clause of each problem; a [`Refusal`] keeps them beside
//! the reason. The findings never decide whether a post is refused: a
//! refusal is an `Err`, with or without findings.
//!
//! The entry points here give the whole refusal. The ones of `posting`
//! give the same refusal as its reason alone.
//! Provenance: our own post path; nothing from vendor posts.

use super::{agie, mounts, per_op, post_script_as, post_script_body_with, script_of, GateProblemKind, GateReport, Posted, PostedFile, PostedMount};
use crate::post::{engine::PostOutput, options::OptionValue, PostWarning};
use crate::post_refusal_groups::{block_swallowed, warning_list};
use crate::schema::PostRef;
use flecs_ecs::prelude::World;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// Why a post was refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refusal {
    /// The whole reason, in the post's own words.
    pub reason: String,
    /// The warnings of the engine that held this post, one for each counted
    /// warning and in its order. Empty when something else refused it.
    pub findings: Vec<PostWarning>,
    /// The problems of the program gate that held this post, in its order.
    /// Empty when something else refused it.
    pub gate: Vec<GateProblem>,
}

/// One problem of the program gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateProblem {
    /// The clause that found it; `None` as [`GateReport::kind_of`] says.
    pub kind: Option<GateProblemKind>,
    pub text: String,
    /// The keys of the operations that it names (#4812).
    pub ops: Vec<String>,
}

impl Refusal {
    /// The refusal of a program that came back with warnings. `scope` names
    /// the mount or the operation, and is empty for the one-file post.
    pub(super) fn by_warnings(scope: &str, out: &PostOutput, hint: String) -> Self {
        let scope = if scope.is_empty() { String::new() } else { format!("{scope}: ") };
        let reason = format!("post blocked - {scope}{}{hint}", warning_list(&out.warnings));
        Self { reason, findings: out.findings.clone(), ..Self::default() }
    }

    /// The refusal of a run in which `onCommand` swallowed records (#7820).
    pub(crate) fn by_swallowed(scope: &str, out: &PostOutput) -> Self {
        Self { reason: block_swallowed(scope, out.swallowed, &out.warnings), findings: out.findings.clone(), ..Self::default() }
    }

    /// The refusal of a gate with problems: `head`, then the problems joined.
    pub(super) fn by_gate(head: &str, report: &GateReport) -> Self {
        let ops = |i: usize| report.problem_ops.iter().filter(|(k, _)| *k == i).flat_map(|(_, keys)| keys.clone()).collect();
        let problem = |(i, p): (usize, &String)| GateProblem { kind: report.kind_of(i), text: p.clone(), ops: ops(i) };
        Self {
            reason: format!("{head} - {}", report.problems.join("; ")),
            gate: report.problems.iter().enumerate().map(problem).collect(),
            ..Self::default()
        }
    }
}

/// The reason, as the refusal has always read.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

/// A refusal that has only its words (no operations, a file that cannot be
/// written).
impl From<String> for Refusal {
    fn from(reason: String) -> Self {
        Self { reason, ..Self::default() }
    }
}

impl From<&str> for Refusal {
    fn from(reason: &str) -> Self {
        Self::from(reason.to_owned())
    }
}

impl From<Refusal> for String {
    fn from(refusal: Refusal) -> Self {
        refusal.reason
    }
}

type Overrides<'a> = Option<&'a BTreeMap<String, OptionValue>>;

/// [`super::post_mounts_with_script_options`], or with `explicit` its form
/// for a resolved post, with the findings of a refusal.
///
/// # Errors
/// The refusal of the post; nothing was written.
pub fn post_mounts_through(
    world: &World,
    out_path: &Path,
    explicit: Option<(&PostRef, &str)>,
    extra: Overrides<'_>,
) -> Result<Vec<PostedMount>, Refusal> {
    mounts::post_mounts_with(world, out_path, true, explicit.map(|(post, cps)| (Some(post), cps)), extra)
}

/// [`super::post_per_op_with_script_options`], or with `explicit` its form
/// for a resolved post, with the findings of a refusal.
///
/// # Errors
/// The refusal of the post; nothing was written.
pub fn post_per_op_through(
    world: &World,
    dir: &Path,
    program: &str,
    explicit: Option<(&PostRef, &str)>,
    extra: Overrides<'_>,
) -> Result<Vec<PostedFile>, Refusal> {
    match explicit {
        None => per_op::per_op_by_setup(world, dir, program, extra, per_op::PerOpMode::Write),
        Some((post, cps)) => per_op::per_op_for_post(world, dir, program, post, cps, extra),
    }
}

/// [`super::post_setup_with_script_options`], with the findings of a refusal.
pub(super) fn post_setup(world: &World, out_path: &Path, extra: Overrides<'_>) -> Result<Posted, Refusal> {
    let post = mounts::single(world, true)?.post;
    let (label, cps) = script_of(&post)?;
    post_script_as(world, out_path, &cps, Some(&label), Some(&post), extra)
}

/// [`super::post_setup_unwritten`], with the findings of a refusal.
///
/// # Errors
/// The refusal of the post.
pub fn post_setup_unwritten(world: &World) -> Result<Posted, Refusal> {
    let post = mounts::single(world, true)?.post;
    if agie::is_native(&post) {
        return Err("Agie Wire EDM jobs require a job directory on the desktop or CLI".into());
    }
    let (label, cps) = script_of(&post)?;
    let posted = post_script_body_with(world, &cps, Some(&label), Some(&post), None);
    match &posted {
        Ok(p) => tracing::info!(bytes = p.program.len(), ops = p.ops, lines = p.lines, "NC program posted, not written"),
        Err(why) => tracing::warn!("NC program not posted: {why}"),
    }
    posted
}
