//! The Jobs tab of the Issues card (#5504, revD slice 10b): one row for the
//! running generation (its operation, the time, the live percent of #4444
//! as a bar, or the step count and a sweeping bar when no total is known,
//! and Cancel), one row for each waiting generation (Cancel takes it out of
//! the queue), and the end of each recent job. A generated or cancelled job
//! shows its end for a few seconds; a failed or refused one stays until the
//! operation generates again (`gen_worker::ended`). The card header shows
//! the running job on every tab ("Calculating Contour1 · 0:42", the bar,
//! Cancel), and the folded Issues pill shows it after its counts.
//! Cancel uses the cancel flag of #4444 (`GenJobs::cancel_running`): the
//! worker stops at its next cancel point and lands nothing; the old path
//! stays. Unlike the view overlay's Cancel, the waiting jobs go on. No
//! command and no project data: the queue is view state.
//! Provenance: our own code, specced from the revD mockups of 2026-11-29
//! (our design notes); no HSMWorks material involved.

use egui::{Align, Layout, RichText, Sense, Ui, Vec2};

use crate::egui_app::colorvision;
use crate::egui_app::theme::Tokens;
use crate::gen_worker::GenProgress;
use crate::gen_worker::ended::JobEnd;
use crate::state::State;

/// The name of each Cancel button (one per row and the header's).
pub(crate) const CANCEL: &str = "Cancel";
/// The bar's width in row heights, and its height in item gaps.
const BAR_ROWS: f32 = 5.0;
const BAR_GAPS: f32 = 1.5;
/// The sweeping bar (no total known): one pass in this many seconds, the
/// segment this share of the track (as the view overlay's bar, #4444).
const SWEEP_SECS: f64 = 1.6;
const SWEEP_SHARE: f32 = 0.25;

/// What a Jobs row shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum JobKind {
    /// The generation on the worker, with its live progress.
    Running(GenProgress),
    /// Waiting in the queue, its place from 1.
    Queued(usize),
    /// Ended, how and how many seconds ago.
    Ended(JobEnd, f64),
}

/// One Jobs row.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct JobRow {
    /// The operation's name.
    pub(crate) name: String,
    pub(crate) kind: JobKind,
}

/// What a click in the tab asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum JobAsk {
    /// Cancel the running generation (the #4444 cancel).
    CancelRunning,
    /// Take this operation out of the queue.
    Unqueue(String),
}

/// The rows: the running job, the queue in order, then the recent ends.
pub(crate) fn collect(state: &State) -> Vec<JobRow> {
    let mut out = Vec::new();
    if let Some(p) = state.gen_progress() {
        out.push(JobRow { name: p.name.clone(), kind: JobKind::Running(p) });
    }
    for (i, name) in state.gen_jobs.queued().into_iter().enumerate() {
        out.push(JobRow { name, kind: JobKind::Queued(i + 1) });
    }
    for e in state.gen_jobs.ended() {
        out.push(JobRow { name: e.name, kind: JobKind::Ended(e.end, e.at.elapsed().as_secs_f64()) });
    }
    out
}

/// The counts of the tab: jobs in work (running and waiting), and ended
/// jobs that failed or were refused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct JobCounts {
    pub(crate) active: usize,
    pub(crate) failed: usize,
}

impl JobCounts {
    pub(crate) fn of(rows: &[JobRow]) -> Self {
        let active = rows.iter().filter(|r| matches!(r.kind, JobKind::Running(_) | JobKind::Queued(_))).count();
        let failed = rows.iter().filter(|r| matches!(r.kind, JobKind::Ended(e, _) if e.stays())).count();
        Self { active, failed }
    }

    /// "Jobs 1", or "Jobs 0 · 1 failed": a failed job is never only a colour.
    pub(crate) fn label(self) -> String {
        if self.failed > 0 { format!("Jobs {} \u{b7} {} failed", self.active, self.failed) } else { format!("Jobs {}", self.active) }
    }
}

/// "0:42", "12:05": the time a job has run.
pub(crate) fn clock(secs: f64) -> String {
    let s = if secs.is_finite() { secs.max(0.0) as u64 } else { 0 };
    format!("{}:{:02}", s / 60, s % 60)
}

/// "Calculating Contour1 · 0:42 · 42 %" (the amount only when known), and
/// "(2 of 3)" when more jobs wait.
pub(crate) fn running_text(p: &GenProgress) -> String {
    let count = if p.total > 1 { format!(" ({} of {})", p.index, p.total) } else { String::new() };
    let amount = p.amount_text();
    let amount = if amount.is_empty() { amount } else { format!(" \u{b7} {amount}") };
    format!("Calculating {}{count} \u{b7} {}{amount}", p.label, clock(p.secs))
}

/// The live bar: filled to the percent, or a sweeping segment when no total
/// is known. Drawn from the theme's track and accent.
fn bar(ui: &mut Ui, p: &GenProgress, pal: &Tokens) {
    let size = Vec2::new(pal.row_height * BAR_ROWS, pal.item_spacing_y * BAR_GAPS);
    let (track, _) = ui.allocate_exact_size(size, Sense::hover());
    let r = track.height() * 0.5;
    ui.painter().rect_filled(track, r, pal.overlay_track);
    let fill = match p.percent {
        Some(pc) => egui::Rect::from_min_size(track.min, Vec2::new(track.width() * f32::from(pc.min(100)) / 100.0, size.y)),
        None => {
            let seg = track.width() * SWEEP_SHARE;
            let phase = (p.secs / SWEEP_SECS).fract() as f32;
            let x0 = track.min.x + phase * (track.width() + seg) - seg;
            ui.ctx().request_repaint();
            egui::Rect::from_min_max(egui::pos2(x0.max(track.min.x), track.min.y), egui::pos2((x0 + seg).min(track.max.x), track.max.y))
        }
    };
    if fill.width() > 0.0 {
        ui.painter().rect_filled(fill, r, pal.accent);
    }
}

/// The header's readout at the right of the tab row, while a job runs:
/// text, bar, Cancel. Returns whether Cancel was clicked.
pub(crate) fn header(ui: &mut Ui, p: &GenProgress, pal: &Tokens) -> bool {
    let clicked = ui.button(CANCEL).on_hover_text(format!("Stop generating {}; its old toolpath stays", p.label)).clicked();
    bar(ui, p, pal);
    ui.label(RichText::new(running_text(p)).color(pal.accent));
    ui.ctx().request_repaint();
    clicked
}

/// Draw the Jobs tab's rows. Returns what a click asked for.
pub(crate) fn draw(ui: &mut Ui, state: &State, pal: &Tokens) -> Option<JobAsk> {
    let rows = collect(state);
    if rows.is_empty() {
        ui.label(RichText::new("No generation runs or waits.").color(pal.text_dim));
        return None;
    }
    let inks = colorvision::text_inks(ui, &state.world);
    let mut ask = None;
    for row in &rows {
        ui.horizontal(|ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                match &row.kind {
                    JobKind::Running(p) => {
                        if ui.button(CANCEL).on_hover_text("Stop this generation; its old toolpath stays, the waiting jobs go on").clicked() {
                            ask = Some(JobAsk::CancelRunning);
                        }
                        bar(ui, p, pal);
                    }
                    JobKind::Queued(_) => {
                        if ui.button(CANCEL).on_hover_text("Take it out of the queue").clicked() {
                            ask = Some(JobAsk::Unqueue(row.name.clone()));
                        }
                    }
                    JobKind::Ended(..) => {}
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let (word, ink, rest) = match &row.kind {
                        JobKind::Running(p) => {
                            let amount = p.amount_text();
                            let amount = if amount.is_empty() { amount } else { format!(" \u{b7} {amount}") };
                            ("\u{25b6} running", pal.accent, format!("{} \u{b7} {}{amount}", p.label, clock(p.secs)))
                        }
                        JobKind::Queued(n) => ("\u{23f8} waiting", pal.text_dim, format!("{} \u{b7} place {n} in the queue", row.name)),
                        JobKind::Ended(end, ago) => {
                            let (glyph, ink) = match end {
                                JobEnd::Generated => ("\u{2714}", pal.text),
                                JobEnd::Cancelled => ("\u{25a0}", pal.text_dim),
                                JobEnd::Refused | JobEnd::Failed => ("\u{2716}", inks.error),
                            };
                            let what = match end {
                                JobEnd::Generated => "new toolpath",
                                JobEnd::Cancelled => "the old toolpath stays",
                                JobEnd::Refused => "the post refuses the new toolpath - see Issues",
                                JobEnd::Failed => "no new toolpath - see the status line",
                            };
                            return draw_ended(ui, glyph, end.word(), ink, &format!("{} \u{b7} {what} \u{b7} {} ago", row.name, clock(*ago)), pal);
                        }
                    };
                    ui.label(RichText::new(word).color(ink).strong());
                    ui.add(egui::Label::new(RichText::new(rest).color(pal.text)).truncate());
                });
            });
        });
    }
    ask
}

/// An ended row: glyph and word in their ink, then the words.
fn draw_ended(ui: &mut Ui, glyph: &str, word: &str, ink: egui::Color32, rest: &str, pal: &Tokens) {
    ui.label(RichText::new(format!("{glyph} {word}")).color(ink).strong());
    ui.add(egui::Label::new(RichText::new(rest).color(pal.text)).truncate());
}

/// Run what the tab asked for.
pub(crate) fn apply(state: &mut State, ask: JobAsk) {
    match ask {
        JobAsk::CancelRunning => {
            if state.gen_jobs.batch.is_some() {
                // A "Regenerate all" batch: the existing cancel of the
                // whole batch; nothing was written, the old paths stay.
                state.cancel_generation();
            } else if let Some(name) = state.gen_jobs.cancel_running() {
                state.status = format!("generation of {name} cancelled - its old toolpath stays");
            }
        }
        JobAsk::Unqueue(name) => {
            if state.gen_jobs.unqueue(&name) {
                state.status = format!("generation of {name} taken out of the queue - its old toolpath stays");
            }
        }
    }
}

/// The folded pill's words for the running job: "Generating Contour1 42 %".
pub(crate) fn pill_text(state: &State) -> Option<String> {
    let p = state.gen_progress()?;
    let amount = p.amount_text();
    Some(if amount.is_empty() { format!("Generating {}", p.label) } else { format!("Generating {} {amount}", p.label) })
}
