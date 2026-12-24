mod backup;
mod envelope;
mod error;
mod file;
mod migrate;
pub mod relink;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::model::{FORMAT_VERSION, Project};

use envelope::Envelope;
pub use error::StoreError;

const PROJECT_FILE: &str = "project.json";
const CORRUPT_FILE: &str = "project.corrupt";
const BACKUP_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenReport {
    pub restored_from_backup: bool,
    pub read_only: bool,
}

#[derive(Debug)]
pub struct ProjectStore {
    dir: PathBuf,
    read_only: bool,
    pub backup_interval: Duration,
}

pub fn exists(dir: &Path) -> bool {
    project_path(dir).is_file() || backup::has_any(dir)
}

impl ProjectStore {
    pub fn create(dir: &Path, project: &Project) -> Result<Self, StoreError> {
        if exists(dir) {
            return Err(StoreError::AlreadyExists);
        }
        fs::create_dir_all(dir)?;
        let mut store = Self::at(dir, false);
        store.save(project)?;
        Ok(store)
    }

    pub fn open(dir: &Path) -> Result<(Self, Project, OpenReport), StoreError> {
        match envelope::load(&project_path(dir)) {
            Ok(envelope) => {
                keep_older_original(dir, &envelope)?;
                Ok(Self::opened(dir, envelope, false))
            }
            Err(damage) if damage.is_missing_or_corrupt() => restore(dir, damage),
            Err(error) => Err(error),
        }
    }

    pub fn save(&mut self, project: &Project) -> Result<(), StoreError> {
        if self.read_only {
            return Err(StoreError::ReadOnly);
        }
        let bytes = envelope::encode(project)?;
        if backup::is_due(&self.dir, self.backup_interval)? {
            backup::write(&self.dir, &bytes)?;
        }
        file::write_atomic(&project_path(&self.dir), &bytes)
    }

    fn at(dir: &Path, read_only: bool) -> Self {
        Self {
            dir: dir.to_path_buf(),
            read_only,
            backup_interval: BACKUP_INTERVAL,
        }
    }

    fn opened(
        dir: &Path,
        envelope: Envelope,
        restored_from_backup: bool,
    ) -> (Self, Project, OpenReport) {
        let read_only = envelope.format_version > FORMAT_VERSION;
        let report = OpenReport {
            restored_from_backup,
            read_only,
        };
        (Self::at(dir, read_only), envelope.project, report)
    }
}

fn restore(
    dir: &Path,
    damage: StoreError,
) -> Result<(ProjectStore, Project, OpenReport), StoreError> {
    let Some(backup) = backup::newest_valid(dir)? else {
        return Err(damage);
    };
    file::rename_if_present(&project_path(dir), &dir.join(CORRUPT_FILE))?;
    file::write_atomic(&project_path(dir), &backup.bytes)?;
    Ok(ProjectStore::opened(dir, backup, true))
}

fn keep_older_original(dir: &Path, envelope: &Envelope) -> Result<(), StoreError> {
    if envelope.format_version >= FORMAT_VERSION {
        return Ok(());
    }
    let name = format!("project.v{}.json", envelope.format_version);
    file::write_atomic(&dir.join(name), &envelope.bytes)
}

fn project_path(dir: &Path) -> PathBuf {
    dir.join(PROJECT_FILE)
}
