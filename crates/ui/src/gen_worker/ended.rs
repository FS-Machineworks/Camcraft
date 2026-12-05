//! #5504: how each background generation of this session ended, for the
//! Jobs tab of the Issues card. A job that generated or was cancelled shows
//! its end for a few seconds. A job that failed, or whose new path the post
//! refuses, stays until the next generation of that operation starts: a
//! failure never leaves the list by a timer (Prime Directive: refusals stay
//! visible). Ephemeral UI state: never a command, never in the project file.
//! Provenance: our own code; no HSMWorks material.

use std::collections::VecDeque;
use std::sync::atomic::Ordering;

use camcraft_app::clock::Instant;

use super::GenJobs;
use crate::operation_state::{OperationState, Word};

/// How long a generated or cancelled job keeps its row, in seconds.
pub const SHOW_SECS: f64 = 8.0;
/// The most ended jobs that are kept.
const KEEP: usize = 6;

/// How one job ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobEnd {
    /// The path landed, and the post accepts it.
    Generated,
    /// The path landed, and the post refuses it (or the tool law blocks it).
    Refused,
    /// The generator refused, the worker stopped, or the result was dropped
    /// because the operation changed while it ran: no new path.
    Failed,
    /// The user cancelled it: no new path, the old one stays.
    Cancelled,
}

impl JobEnd {
    /// The end as a word, never as a colour alone.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            JobEnd::Generated => "generated",
            JobEnd::Refused => "refused",
            JobEnd::Failed => "failed",
            JobEnd::Cancelled => "cancelled",
        }
    }

    /// A failure: it stays until the operation generates again.
    #[must_use]
    pub fn stays(self) -> bool {
        matches!(self, JobEnd::Refused | JobEnd::Failed)
    }
}

/// One ended job.
#[derive(Clone, Debug)]
pub struct EndedJob {
    /// The operation's name.
    pub name: String,
    pub end: JobEnd,
    pub at: Instant,
}

impl EndedJob {
    /// Whether the Jobs tab shows it now.
    #[must_use]
    pub fn shown(&self) -> bool {
        self.end.stays() || self.at.elapsed().as_secs_f64() < SHOW_SECS
    }
}

/// The ended jobs, the newest last.
#[derive(Default)]
pub struct Ended(VecDeque<EndedJob>);

impl Ended {
    /// Record how the job of `name` ended. It replaces an older end of the
    /// same operation. Over the limit, the oldest end that is not a failure
    /// goes first.
    pub(crate) fn push(&mut self, name: &str, end: JobEnd) {
        self.forget(name);
        self.0.push_back(EndedJob { name: name.to_owned(), end, at: Instant::now() });
        while self.0.len() > KEEP {
            let drop = self.0.iter().position(|j| !j.end.stays()).unwrap_or(0);
            self.0.remove(drop);
        }
    }

    /// A new generation of `name` starts: its old end leaves the list.
    pub(crate) fn forget(&mut self, name: &str) {
        self.0.retain(|j| j.name != name);
    }

    /// The ends the Jobs tab shows now, the newest first.
    #[must_use]
    pub fn shown(&self) -> Vec<EndedJob> {
        self.0.iter().rev().filter(|j| j.shown()).cloned().collect()
    }
}

impl GenJobs {
    /// #5504: the operations that wait, in queue order.
    #[must_use]
    pub fn queued(&self) -> Vec<String> {
        self.queue.iter().cloned().collect()
    }

    /// #5504: take operation `name` out of the queue before it starts.
    /// Returns whether it waited there.
    pub(crate) fn unqueue(&mut self, name: &str) -> bool {
        let before = self.queue.len();
        self.queue.retain(|n| n != name);
        before != self.queue.len()
    }

    /// #5504: cancel only the running job: its cancel flag is set (the
    /// #4444 cancel), its result has no listener, and the queue goes on at
    /// the next poll. Returns the operation that was running.
    pub(crate) fn cancel_running(&mut self) -> Option<String> {
        let r = self.running.take()?;
        self.rx = None;
        self.done += 1;
        r.cancel.store(true, Ordering::Relaxed);
        self.ended.push(&r.name, JobEnd::Cancelled);
        Some(r.name)
    }

    /// #5504: how the jobs of this session ended, the newest first.
    #[must_use]
    pub fn ended(&self) -> Vec<EndedJob> {
        self.ended.shown()
    }

    /// For tests: queue `name` behind the running job, without staging it.
    #[cfg(test)]
    pub(crate) fn queue_with(&mut self, name: &str) {
        self.queue.push_back(name.to_owned());
    }
}

/// #5504: how a landed job ended, by the operation's one state (#5488): a
/// path that the post refuses, or that the tool law blocks, is "refused".
pub(super) fn job_end(os: Option<&OperationState>) -> JobEnd {
    match os.map(|o| o.word) {
        Some(Word::Blocked | Word::PostRefused) => JobEnd::Refused,
        _ => JobEnd::Generated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_is_never_evicted_before_an_ordinary_end() {
        let mut e = Ended::default();
        e.push("Bad", JobEnd::Failed);
        for i in 0..KEEP {
            e.push(&format!("Op{i}"), JobEnd::Generated);
        }
        assert!(e.shown().iter().any(|j| j.name == "Bad" && j.end == JobEnd::Failed), "the failure stays");
        e.forget("Bad");
        assert!(!e.shown().iter().any(|j| j.name == "Bad"), "a new run of the operation clears it");
    }
}
