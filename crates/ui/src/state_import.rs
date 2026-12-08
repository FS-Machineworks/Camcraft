//! Landing a completed model import on the UI thread (#5127).
//! Provenance: CamCraft's own import, command and UI status laws.

use camcraft_app::commands::{CommandError, ImportFixture, ImportModel, UpdateModel};
use camcraft_app::model;
use camcraft_app::schema::ModelSource;

use super::{ErrorScope, State, timed_import_status};

impl State {
    /// Called on this thread when a worker result arrives (or inline
    /// fallback completes). Execution stays a normal history command.
    pub(super) fn finish_import(&mut self, result: Result<ImportModel, CommandError>) {
        self.finish_import_inner(result);
        // #3659: the next unit question comes after this import has landed.
        self.promote_step_units_question();
    }

    fn finish_import_inner(&mut self, result: Result<ImportModel, CommandError>) {
        // #662: the file a landed import came from joins the recent models.
        let file = self.import_file.take();
        let secs = self
            .import_started
            .take()
            .map_or(0.0, |time| time.elapsed().as_secs_f64());
        match result {
            Ok(mut command) => {
                // #5955: a landed import ends the row of an earlier failure.
                self.import_failure = None;
                let changed = if command.notes.is_empty() {
                    String::new()
                } else {
                    format!(" - {}", command.notes.join("; "))
                };
                if let Some(binding) = self.import_as_fixture.take() {
                    let target = match file.as_deref() {
                        Some(path) => fixture_link_target(
                            &self.world,
                            path,
                            self.project_path.as_deref(),
                        ),
                        None => Ok(None),
                    };
                    match target {
                        Ok(Some((linked, link))) => {
                            if linked != command.name {
                                command = command.renamed(&linked);
                            }
                            if let Some(source) = command.source.as_mut() {
                                // #3691: the folder the text is read against rides too.
                                source.path = link.path;
                                source.base = link.base;
                            }
                        }
                        Ok(None) => {}
                        Err(error) => {
                            self.refuse(
                                ErrorScope::Setup,
                                format!("fixture not imported: {error}"),
                            );
                            return;
                        }
                    }
                    self.finish_fixture_import(command, binding, file.as_deref(), secs, &changed);
                    return;
                }
                if let Some(path) = file.as_deref() {
                    match self.finish_linked_import(&command, path, secs, &changed) {
                        Ok(true) => return,
                        Ok(false) => {}
                        Err(error) => {
                            self.import_failed(Some(path), error.to_string());
                            return;
                        }
                    }

                }
                self.finish_single_import(command, file.as_deref(), secs, &changed);
            }
            Err(CommandError::Import(camcraft_app::geometry::ImportError::StepUnitsMissing))
                if file.is_some() =>
            {
                let as_fixture = self.import_as_fixture.take();
                if let Some(path) = file {
                    self.ask_step_units(path, as_fixture);
                }
            }

            Err(error) => {
                self.import_as_fixture = None;
                self.import_failed(file.as_deref(), error.to_string());
            }
        }

    }

    /// #5955: the file's name as the user picked it, its extension kept.
    pub(super) fn file_name(path: &std::path::Path) -> String {
        path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
    }

    /// #5955: a failed import says so on the status, in the Issues card
    /// and in the kit's notice; the document is unchanged.
    fn import_failed(&mut self, file: Option<&std::path::Path>, reason: String) {
        self.status = format!("import refused: {reason}");
        let file = file.map_or_else(|| "The model".to_owned(), Self::file_name);
        self.import_failure = Some(crate::egui_app::import_failure::ImportFailure::new(file, reason));
    }

    /// #5955: Cancel of the import progress. The running import and the
    /// queued ones are dropped; a worker still running finishes in the
    /// background and its result is discarded (no receiver), so nothing
    /// lands in the document and no history entry is written.
    pub(crate) fn cancel_import(&mut self) {
        let running = self.import_rx.take().is_some();
        let queued = self.import_queue.len();
        self.import_queue.clear();
        let file = self.import_file.take();
        self.import_started = None;
        self.import_as_fixture = None;
        if !running && queued == 0 {
            return;
        }
        let name = file.as_deref().map_or_else(|| "the model".to_owned(), Self::file_name);
        self.status = format!("import of {name} cancelled - the document is unchanged");
        diag_info!("import: cancelled ({name}, {queued} queued dropped)");
        // The questions that waited behind this import are not lost.
        self.promote_step_units_question();
    }

    /// The running import's file and seconds, `None` while none runs.
    pub(crate) fn import_progress(&self) -> Option<(String, f64)> {
        self.import_rx.as_ref()?;
        let name = self.import_file.as_deref().map_or_else(|| "model".to_owned(), Self::file_name);
        let secs = self.import_started.map_or(0.0, |t| t.elapsed().as_secs_f64());
        Some((name, secs))
    }

    /// Tests: an import whose result comes through `rx`, which the test
    /// holds, so no frame races a real importer.
    #[cfg(test)]
    pub(crate) fn import_with_for_test(&mut self, path: std::path::PathBuf, rx: std::sync::mpsc::Receiver<Result<ImportModel, CommandError>>) {
        self.import_file = Some(path);
        self.import_started = Some(std::time::Instant::now());
        self.import_rx = Some(rx);
    }

    fn finish_fixture_import(
        &mut self,
        command: ImportModel,
        binding: Option<String>,
        file: Option<&std::path::Path>,
        secs: f64,
        changed: &str,
    ) {
        let name = command.name.clone();
        match ImportFixture::new(&self.world, command, binding.as_deref()) {
            Ok(command) => {
                let verb = match command.update_summary() {
                    Some(summary) => timed_import_status(
                        secs,
                        &format!("updated {name}"),
                        &format!(" ({summary})"),
                    ),
                    None => timed_import_status(secs, &format!("imported {name}"), ""),
                };
                self.history.execute(&self.world, command);
                self.doc_version += 1;
                self.note_recent_model(file);
                self.status = match binding {
                    Some(setup) => {
                        format!("{verb}; marked as {setup}'s fixture{changed}")
                    }
                    None => format!("{verb}; marked as a fixture{changed}"),
                };
            }
            Err(error) => {
                self.refuse(ErrorScope::Setup, format!("fixture not imported: {error}"));
            }
        }
    }

    fn finish_single_import(
        &mut self,
        command: ImportModel,
        file: Option<&std::path::Path>,
        secs: f64,
        changed: &str,
    ) {
        let name = command.name.clone();
        if model::find_by_name(&self.world, &name).is_some() {
            let (coarse, budget, hole) = (command.coarse_mm, command.facet_budget, command.hole);
            match UpdateModel::new(&self.world, &name, command.mesh).map(|update| {
                update
                    .with_fidelity(coarse)
                    .with_file_tolerance(command.file_tolerance)
                    .with_coarse_cause(command.coarse_cause)
                    .with_hole(hole)
                    .with_budget(budget)
                    .with_step_source(command.step_source)
                    .with_source(command.source)
                    .with_source_faces(command.source_faces)
            }) {
                Ok(update) => {
                    let summary = update.summary();
                    self.history.execute(&self.world, update);
                    self.doc_version += 1;
                    self.note_recent_model(file);
                    self.status = format!(
                        "{}{changed}",
                        timed_import_status(
                            secs,
                            &format!("updated {name}"),
                            &format!(" ({summary})"),
                        )
                    );
                }
                Err(error) => self.status = format!("import refused: {error}"),
            }
        } else if self.refuse_model_group_name(&name) {
            return;
        } else {
            self.history.execute(&self.world, command);
            self.doc_version += 1;
            self.note_recent_model(file);
            self.status = format!(
                "{}{changed}",
                timed_import_status(secs, &format!("imported {name}"), "")
            );
        }
        if let Some((entity, chord)) = model::find_by_name(&self.world, &name).and_then(|entity| {
            camcraft_app::model_fidelity::chord_of(&self.world, &entity)
                .map(|chord| (entity, chord))
        }) {
            let said = camcraft_app::mesh_open::summary(&self.world, &entity, chord);
            self.status = format!("{} - {said}", self.status);
        }
    }
}

fn fixture_link_target(
    world: &flecs_ecs::prelude::World,
    path: &std::path::Path,
    project: Option<&std::path::Path>,
) -> Result<Option<(String, ModelSource)>, String> {
    let mut links = camcraft_app::model_source::linked_models_at(world, path, project)
        .map_err(|error| format!("cannot resolve {}: {error}", path.display()))?;
    let fixtures: Vec<_> = links
        .iter()
        .filter(|(name, _)| {
            model::find_by_name(world, name)
                .is_some_and(|entity| model::is_fixture(world, &entity))
        })
        .cloned()
        .collect();
    match fixtures.as_slice() {
        [fixture] => Ok(Some(fixture.clone())),
        [] if links.len() == 1 => Ok(links.pop()),
        [] if links.is_empty() => Ok(None),
        _ => {
            let names = links
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            Err(format!(
                "the imported file is linked to several models ({names}); select one unambiguous fixture"
            ))
        }
    }
}
