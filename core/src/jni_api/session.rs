use crate::edit::{Command, EditError, History, Step, apply};
use crate::interchange::{to_edl, to_fcpxml, to_otio};
use crate::model::{Project, Sequence, Track, TrackKind};
use crate::store::{OpenReport, ProjectStore, exists};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

const HISTORY_LIMIT: usize = 100;

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Request {
    Command { command: Box<Command> },
    Undo { sequence_id: String },
    Redo { sequence_id: String },
    State,
    Export { format: Format, sequence_id: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Format {
    Edl,
    Otio,
    Fcpxml,
}

pub struct Session {
    store: ProjectStore,
    project: Project,
    history: History,
    report: OpenReport,
}

impl Session {
    pub fn open(directory: &Path, default_name: &str) -> Result<Self, String> {
        let (store, project, report) = if exists(directory) {
            ProjectStore::open(directory).map_err(|e| e.to_string())?
        } else {
            let project = new_project(directory, default_name);
            let store = ProjectStore::create(directory, &project).map_err(|e| e.to_string())?;
            (
                store,
                project,
                OpenReport {
                    restored_from_backup: false,
                    read_only: false,
                },
            )
        };
        Ok(Self {
            store,
            project,
            history: History::new(HISTORY_LIMIT),
            report,
        })
    }

    pub fn dispatch(&mut self, request: &str) -> Result<Value, String> {
        match serde_json::from_str(request).map_err(|e| e.to_string())? {
            Request::Command { command } => self.run(*command)?,
            Request::Undo { sequence_id } => self.undo(&sequence_id)?,
            Request::Redo { sequence_id } => self.redo(&sequence_id)?,
            Request::State => {}
            Request::Export {
                format,
                sequence_id,
            } => return self.export(format, &sequence_id).map(Value::String),
        }
        Ok(self.state())
    }

    fn run(&mut self, command: Command) -> Result<(), String> {
        self.ensure_writable()?;
        let scope = command.undo_scope();
        let before = self.project.clone();
        apply(&mut self.project, command).map_err(|e| e.to_string())?;
        if let Err(error) = self.store.save(&self.project) {
            self.project = before;
            return Err(error.to_string());
        }
        if let Some(scope) = scope {
            self.history.record(scope, before);
        }
        self.history.forget_missing_sequences(&self.project);
        Ok(())
    }

    fn undo(&mut self, sequence_id: &str) -> Result<(), String> {
        self.ensure_writable()?;
        self.ensure_sequence(sequence_id)?;
        let step = self
            .history
            .prepare_undo(&self.project, sequence_id)
            .map_err(|e| e.to_string())?;
        self.settle(step)
    }

    fn redo(&mut self, sequence_id: &str) -> Result<(), String> {
        self.ensure_writable()?;
        self.ensure_sequence(sequence_id)?;
        let step = self
            .history
            .prepare_redo(&self.project, sequence_id)
            .map_err(|e| e.to_string())?;
        self.settle(step)
    }

    fn settle(&mut self, step: Option<Step>) -> Result<(), String> {
        let Some(step) = step else {
            return Ok(());
        };
        self.store.save(step.project()).map_err(|e| e.to_string())?;
        self.project = self.history.commit(step);
        self.history.forget_missing_sequences(&self.project);
        Ok(())
    }

    fn ensure_sequence(&self, sequence_id: &str) -> Result<&Sequence, String> {
        self.project.sequence(sequence_id).ok_or_else(|| {
            EditError::NotFound {
                entity: "sequence",
                id: sequence_id.to_owned(),
            }
            .to_string()
        })
    }

    fn ensure_writable(&self) -> Result<(), String> {
        if self.report.read_only {
            return Err("This project was saved by a newer version and is read-only".into());
        }
        Ok(())
    }

    fn export(&self, format: Format, sequence_id: &str) -> Result<String, String> {
        let sequence = self.ensure_sequence(sequence_id)?;
        if sequence
            .tracks
            .iter()
            .flat_map(|track| &track.clips)
            .any(|clip| clip.reversed)
        {
            return Err("Timeline interchange cannot export reverse clips. Render a video or remove the reverse edits before exporting the timeline.".into());
        }
        Ok(match format {
            Format::Edl => to_edl(&self.project, sequence),
            Format::Otio => to_otio(&self.project, sequence),
            Format::Fcpxml => to_fcpxml(&self.project, sequence),
        })
    }

    fn state(&self) -> Value {
        let context = self.project.active_sequence_id.as_str();
        json!({
            "project": self.project,
            "canUndo": self.history.can_undo(context),
            "canRedo": self.history.can_redo(context),
            "restoredFromBackup": self.report.restored_from_backup,
            "readOnly": self.report.read_only,
        })
    }
}

fn new_project(directory: &Path, name: &str) -> Project {
    let id = directory
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut project = Project {
        id,
        name: name.to_owned(),
        ..Project::default()
    };
    let tracks: Vec<Track> = [(TrackKind::Video, "V1"), (TrackKind::Audio, "A1")]
        .into_iter()
        .map(|(kind, label)| Track {
            id: project.alloc_id("track"),
            name: label.to_owned(),
            kind,
            ..Track::default()
        })
        .collect();
    project.sequences[0].tracks = tracks;
    project
}
