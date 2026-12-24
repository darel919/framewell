use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::envelope::{self, Envelope};
use super::error::StoreError;
use super::file;

const DIR_NAME: &str = "backups";
const KEEP: usize = 20;
const DIGITS: usize = 10;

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

pub fn write(store_dir: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let folder = store_dir.join(DIR_NAME);
    let mut backups = list(store_dir)?;
    let sequence = backups.last().map_or(1, |backup| backup.sequence + 1);
    fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{sequence:0width$}.json", width = DIGITS));
    file::write_atomic(&path, bytes)?;
    backups.push(Backup { sequence, path });
    let excess = backups.len().saturating_sub(KEEP);
    for stale in backups.drain(..excess) {
        fs::remove_file(stale.path)?;
    }
    Ok(())
}

pub fn newest_valid(store_dir: &Path) -> Result<Option<Envelope>, StoreError> {
    for backup in list(store_dir)?.into_iter().rev() {
        match envelope::load(&backup.path) {
            Ok(envelope) => return Ok(Some(envelope)),
            Err(error) if error.is_unusable_backup() => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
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
