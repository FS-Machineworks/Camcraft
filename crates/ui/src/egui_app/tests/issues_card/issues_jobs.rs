//! #5504 (revD slice 10b): the Jobs tab of the Issues card. A running
//! generation is one row with its live percent and Cancel; Cancel stops it
//! with the #4444 cancel flag and the old path stays; a waiting job's
//! Cancel takes it out of the queue; the header and the folded pill show
//! the running job.
//! Gate map: covers ui::egui_app::issues_card (jobs), ui::gen_worker (ended)
//! and ui::egui_app::workspace (issues_fold).
//! Provenance: our own tests over our own UI; no HSMWorks material.

use std::sync::atomic::Ordering;
use std::sync::mpsc;

use super::super::pane_fold::{chip_texts, seeded};
use super::super::structural::painted;
use super::*;
use crate::egui_app::issues_card::jobs::{self, CANCEL, JobKind};
use crate::gen_worker::ended::JobEnd;

type Sender = mpsc::Sender<Result<camcraft_app::commands::GenerateOperation, camcraft_app::commands::CommandError>>;

/// Start a fake running job of Contour1 at 25 %, then open the Jobs tab.
/// The sender keeps the job running while the test holds it.
fn running_on_jobs_tab(h: &mut H) -> (std::sync::Arc<std::sync::atomic::AtomicBool>, Sender) {
    let (tx, rx) = mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    let (flag, progress) = h.state().state.gen_jobs.running_handles().expect("a running job");
    progress.add_total(4);
    progress.add_steps(1);
    // The pill's line grows with the job: let it settle before the click.
    h.run_steps(3);
    open_card(h);
    h.get_by_label("Jobs 1").click();
    h.run_steps(3);
    (flag, tx)
}

#[test]
fn a_running_generation_shows_one_job_row_with_cancel() {
    let mut h = seeded();
    let _job = running_on_jobs_tab(&mut h);
    let rows = jobs::collect(&h.state().state);
    assert_eq!(rows.len(), 1, "one job row: {rows:?}");
    assert!(matches!(&rows[0].kind, JobKind::Running(p) if p.percent == Some(25) && p.name == "Contour1"), "{rows:?}");
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().any(|t| t.contains("running")), "the row says running: {texts:?}");
    assert!(texts.iter().any(|t| t.starts_with("Contour1") && t.contains("25 %")), "the row shows the percent: {texts:?}");
    let cancel = h.get_by_label(CANCEL).rect();
    let card = h.state().dock.rect_of(&Tab::Issues).expect("the card is open");
    assert!(card.contains_rect(cancel), "Cancel {cancel:?} is whole in the card {card:?}");
}

#[test]
fn cancel_in_the_row_stops_the_generation() {
    let mut h = seeded();
    let (flag, _tx) = running_on_jobs_tab(&mut h);
    let done = h.state().state.history.done_len();
    h.get_by_label(CANCEL).click();
    h.run_steps(3);
    assert!(flag.load(Ordering::Relaxed), "the worker's cancel flag is set (#4444)");
    assert!(h.state().state.gen_progress().is_none(), "nothing runs any more");
    assert_eq!(h.state().state.history.done_len(), done, "no history entry: the old path stays");
    let rows = jobs::collect(&h.state().state);
    assert!(
        rows.iter().any(|r| r.name == "Contour1" && matches!(r.kind, JobKind::Ended(JobEnd::Cancelled, _))),
        "the row shows the cancelled end: {rows:?}"
    );
    assert!(h.state().state.status.contains("cancelled"), "the status line says it: {}", h.state().state.status);
}

#[test]
fn a_waiting_jobs_cancel_takes_it_out_of_the_queue_and_the_running_job_goes_on() {
    let mut h = seeded();
    let (flag, _tx) = running_on_jobs_tab(&mut h);
    h.state_mut().state.gen_jobs.queue_with("Waiting1");
    h.run_steps(3);
    assert!(h.query_by_label("Jobs 2").is_some(), "the tab counts the waiting job");
    let cancels = h.get_all_by_label(CANCEL).collect::<Vec<_>>();
    assert_eq!(cancels.len(), 2, "a Cancel for each job");
    cancels[1].click();
    h.run_steps(3);
    assert!(h.state().state.gen_jobs.queued().is_empty(), "the waiting job left the queue");
    assert!(!flag.load(Ordering::Relaxed), "the running job goes on");
    assert!(h.state().state.gen_progress().is_some());
}

#[test]
fn the_header_and_the_folded_pill_show_the_running_job() {
    let mut h = seeded();
    let (tx, rx) = mpsc::channel();
    h.state_mut().state.gen_jobs.run_with("Contour1", rx);
    let (_, progress) = h.state().state.gen_jobs.running_handles().expect("a running job");
    progress.add_total(2);
    progress.add_steps(1);
    h.run_steps(3);
    let texts = chip_texts(&h, &Tab::Issues);
    assert!(texts.iter().any(|t| t.contains("Generating Contour1 50 %")), "the pill shows the job: {texts:?}");
    let line = texts.iter().find(|t| t.contains("Generating")).cloned().unwrap_or_default();
    let (failed, job) = (line.find("1 failed"), line.find("Generating"));
    assert!(failed.is_some() && failed < job, "the counts come first, so a cut never hides a failure: {line}");
    open_card(&mut h);
    let texts: Vec<String> = painted(&h).into_iter().map(|(t, _)| t).collect();
    assert!(texts.iter().any(|t| t.starts_with("Calculating Contour1 \u{b7} ")), "the header shows the job on the Issues tab: {texts:?}");
    drop(tx);
}
