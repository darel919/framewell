use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::model::FORMAT_VERSION;

use super::envelope::{self, Envelope};
use super::error::StoreError;
use super::file;

const DIR_NAME: &str = "backups";
const KEEP: usize = 20;
const DIGITS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub id: u64,
    pub modified_ms: i64,
    pub size_bytes: u64,
}

struct Backup {
    sequence: u64,
    path: PathBuf,
}

pub fn has_any(store_dir: &Path) -> bool {
    list(store_dir).is_ok_and(|backups| !backups.is_empty())
}

pub fn is_due(store_dir: &Path, interval: Duration) -> Result<bool, StoreError> {
    let Some(newest) = list(store_dir)?.pop() else {
        return Ok(true);
    };
    let modified = fs::metadata(&newest.path)?.modified()?;
    match SystemTime::now().duration_since(modified) {
        Ok(elapsed) => Ok(elapsed >= interval),
        Err(_) => Ok(true),
    }
}

pub fn stage(store_dir: &Path, bytes: &[u8]) -> Result<PathBuf, StoreError> {
    let folder = store_dir.join(DIR_NAME);
    let backups = list(store_dir)?;
    let sequence = backups.last().map_or(1, |backup| backup.sequence + 1);
    remove_oldest(backups, KEEP - 1)?;
    fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{sequence:0width$}.json", width = DIGITS));
    file::write_atomic(&path, bytes)?;
    Ok(path)
}

fn remove_oldest(backups: Vec<Backup>, keep: usize) -> Result<(), StoreError> {
    let excess = backups.len().saturating_sub(keep);
    for stale in backups.into_iter().take(excess) {
        fs::remove_file(stale.path)?;
    }
    Ok(())
}

pub fn list_valid(store_dir: &Path) -> Result<Vec<BackupInfo>, StoreError> {
    let mut infos = Vec::new();
    for backup in list(store_dir)?.into_iter().rev() {
        if let Some(envelope) = validated(&backup.path)? {
            infos.push(BackupInfo {
                id: backup.sequence,
                modified_ms: modified_ms(&backup.path)?,
                size_bytes: envelope.bytes.len() as u64,
            });
        }
    }
    Ok(infos)
}

pub fn load(store_dir: &Path, id: u64) -> Result<Envelope, StoreError> {
    let backup = list(store_dir)?
        .into_iter()
        .find(|backup| backup.sequence == id)
        .ok_or(StoreError::MissingBackup)?;
    validated(&backup.path)?.ok_or(StoreError::MissingBackup)
}

pub fn newest_valid(store_dir: &Path) -> Result<Option<Envelope>, StoreError> {
    for backup in list(store_dir)?.into_iter().rev() {
        if let Some(envelope) = validated(&backup.path)? {
            return Ok(Some(envelope));
        }
    }
    Ok(None)
}

fn validated(path: &Path) -> Result<Option<Envelope>, StoreError> {
    match envelope::load(path) {
        Ok(envelope) if envelope.format_version <= FORMAT_VERSION => Ok(Some(envelope)),
        Ok(_) => Ok(None),
        Err(error) if error.is_unusable_backup() => Ok(None),
        Err(error) => Err(error),
    }
}

fn modified_ms(path: &Path) -> Result<i64, StoreError> {
    let modified = fs::metadata(path)?.modified()?;
    Ok(match modified.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
        Err(before) => -i64::try_from(before.duration().as_millis()).unwrap_or(i64::MAX),
    })
}

fn list(store_dir: &Path) -> Result<Vec<Backup>, StoreError> {
    let entries = match fs::read_dir(store_dir.join(DIR_NAME)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut backups = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if let Some(sequence) = sequence_of(&path) {
            backups.push(Backup { sequence, path });
        }
    }
    backups.sort_unstable_by_key(|backup| backup.sequence);
    Ok(backups)
}

fn sequence_of(path: &Path) -> Option<u64> {
    let digits = path.file_name()?.to_str()?.strip_suffix(".json")?;
    if digits.len() != DIGITS || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
