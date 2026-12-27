mod backup;
mod envelope;
mod error;
mod file;
mod held;
mod migrate;
pub mod relink;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::model::{FORMAT_VERSION, Project};

pub use backup::BackupInfo;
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

pub fn list_backups(dir: &Path) -> Result<Vec<BackupInfo>, StoreError> {
    backup::list_valid(dir)
}

pub(crate) fn load_snapshot(path: &Path) -> Result<Project, StoreError> {
    let snapshot = envelope::load(path)?;
    if snapshot.format_version > FORMAT_VERSION {
        return Err(StoreError::ReadOnly);
    }
    Ok(snapshot.project)
}

pub fn restore_backup(dir: &Path, id: u64) -> Result<(), StoreError> {
    let source = backup::load(dir, id)?;
    let staged = match read_current(dir)? {
        Some(current) if envelope::saved_by_newer(&current) => return Err(StoreError::ReadOnly),
        Some(current) => Some(backup::stage(dir, &current)?),
        None => None,
    };
    replace_primary(dir, &source.bytes, staged)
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
            Ok(envelope) => Self::from_envelope(dir, envelope, false),
            Err(damage) if damage.is_missing_or_corrupt() => restore(dir, damage),
            Err(error) => Err(error),
        }
    }

    pub fn save(&mut self, project: &Project) -> Result<(), StoreError> {
        if self.read_only {
            return Err(StoreError::ReadOnly);
        }
        let bytes = envelope::encode(project)?;
        let staged = if backup::is_due(&self.dir, self.backup_interval)? {
            Some(backup::stage(&self.dir, &bytes)?)
        } else {
            None
        };
        replace_primary(&self.dir, &bytes, staged)
    }

    fn at(dir: &Path, read_only: bool) -> Self {
        Self {
            dir: dir.to_path_buf(),
            read_only,
            backup_interval: BACKUP_INTERVAL,
        }
    }

    fn from_envelope(
        dir: &Path,
        envelope: Envelope,
        restored_from_backup: bool,
    ) -> Result<(Self, Project, OpenReport), StoreError> {
        let read_only = envelope.format_version > FORMAT_VERSION;
        let migrating = envelope.format_version < FORMAT_VERSION;
        if migrating {
            keep_older_original(dir, &envelope)?;
        }
        let mut store = Self::at(dir, read_only);
        if migrating {
            store.save(&envelope.project)?;
        }
        let report = OpenReport {
            restored_from_backup,
            read_only,
        };
        Ok((store, envelope.project, report))
    }
}

fn replace_primary(dir: &Path, bytes: &[u8], staged: Option<PathBuf>) -> Result<(), StoreError> {
    if let Err(error) = file::write_atomic(&project_path(dir), bytes) {
        if let Some(path) = staged {
            let _ = fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(())
}

fn read_current(dir: &Path) -> Result<Option<Vec<u8>>, StoreError> {
    match file::read_capped(&project_path(dir)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(StoreError::NotFound) => Ok(None),
        Err(error) => Err(error),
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
    ProjectStore::from_envelope(dir, backup, true)
}

fn keep_older_original(dir: &Path, envelope: &Envelope) -> Result<(), StoreError> {
    if envelope.format_version >= FORMAT_VERSION {
        return Ok(());
    }
    let mut attempt = 0;
    loop {
        let path = dir.join(original_name(envelope.format_version, attempt));
        match fs::read(&path) {
            Ok(existing) if existing == envelope.bytes => return Ok(()),
            Ok(_) => attempt += 1,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return file::write_atomic(&path, &envelope.bytes);
            }
            Err(error) => return Err(error.into()),
        }
    }
}

fn original_name(format_version: u32, attempt: u32) -> String {
    match attempt {
        0 => format!("project.v{format_version}.json"),
        n => format!("project.v{format_version}-{}.json", n + 1),
    }
}

fn project_path(dir: &Path) -> PathBuf {
    dir.join(PROJECT_FILE)
}
