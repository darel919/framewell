use crate::edit::{Command, History, apply};
use crate::interchange::{to_edl, to_fcpxml, to_otio};
use crate::model::{Project, Track, TrackKind};
use crate::store::{OpenReport, ProjectStore, exists};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

const HISTORY_LIMIT: usize = 100;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Request {
    Command { command: Box<Command> },
    Undo,
    Redo,
    State,
    Export { format: Format },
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
            Request::Undo => self.step(History::peek_undo, History::undo)?,
            Request::Redo => self.step(History::peek_redo, History::redo)?,
            Request::State => {}
            Request::Export { format } => return Ok(Value::String(self.export(format))),
        }
        Ok(self.state())
    }

    fn run(&mut self, command: Command) -> Result<(), String> {
        self.ensure_writable()?;
        let navigation = matches!(command, Command::SwitchSequence { .. });
        let before = self.project.clone();
        apply(&mut self.project, command).map_err(|e| e.to_string())?;
        if let Err(error) = self.store.save(&self.project) {
            self.project = before;
            return Err(error.to_string());
        }
        if !navigation {
            self.history.record(before);
        }
        Ok(())
    }

    fn step(
        &mut self,
        peek: fn(&History) -> Option<&Project>,
        move_step: fn(&mut History, &mut Project) -> bool,
    ) -> Result<(), String> {
        self.ensure_writable()?;
        let Some(next) = peek(&self.history) else {
            return Ok(());
        };
        self.store.save(next).map_err(|e| e.to_string())?;
        move_step(&mut self.history, &mut self.project);
        Ok(())
    }

    fn ensure_writable(&self) -> Result<(), String> {
        if self.report.read_only {
            return Err("This project was saved by a newer version and is read-only".into());
        }
        Ok(())
    }

    fn export(&self, format: Format) -> String {
        match format {
            Format::Edl => to_edl(&self.project),
            Format::Otio => to_otio(&self.project),
            Format::Fcpxml => to_fcpxml(&self.project),
        }
    }

    fn state(&self) -> Value {
        json!({
            "project": self.project,
            "canUndo": self.history.can_undo(),
            "canRedo": self.history.can_redo(),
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
    for (kind, label) in [(TrackKind::Video, "V1"), (TrackKind::Audio, "A1")] {
        let track_id = project.alloc_id("track");
        project.tracks.push(Track {
            id: track_id,
            name: label.to_owned(),
            kind,
            ..Track::default()
        });
    }
    project
}
