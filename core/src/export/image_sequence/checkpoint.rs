use crate::export::{digest, image_plan::Plan, image_png};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(super) struct Checkpoints<'a> {
    directory: &'a Path,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FrameRecord {
    pub digest: String,
    pub row: Option<String>,
    pub published: bool,
}

impl<'a> Checkpoints<'a> {
    pub fn open(directory: &'a Path, identity: &str) -> Result<Self, String> {
        fs::create_dir_all(directory).map_err(error)?;
        let path = directory.join("identity");
        match fs::read_to_string(&path) {
            Ok(found) if found == identity => {}
            Ok(_) => return Err("The project, source, destination or renderer changed. Discard the paused job before starting a new export.".into()),
            Err(failure) if failure.kind() == ErrorKind::NotFound => atomic_write(&path, identity.as_bytes())?,
            Err(failure) => return Err(error(failure)),
        }
        Ok(Self { directory })
    }

    pub fn existing(directory: &'a Path) -> Self {
        Self { directory }
    }

    pub fn latest(&self) -> Result<Option<(i64, FrameRecord)>, String> {
        let entries = match fs::read_dir(self.directory) {
            Ok(entries) => entries,
            Err(failure) if failure.kind() == ErrorKind::NotFound => return Ok(None),
            Err(failure) => return Err(error(failure)),
        };
        let mut latest = None;
        for entry in entries {
            let path = entry.map_err(error)?.path();
            if path.extension().is_some_and(|suffix| suffix == "json")
                && let Some(index) = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .and_then(|stem| stem.parse::<i64>().ok())
            {
                latest = Some(latest.map_or(index, |previous: i64| previous.max(index)));
            }
        }
        match latest {
            Some(index) => Ok(self.record(index)?.map(|record| (index, record))),
            None => Ok(None),
        }
    }

    pub fn stage(&self) -> PathBuf {
        self.directory.join("frame.png")
    }

    pub fn record(&self, index: i64) -> Result<Option<FrameRecord>, String> {
        match fs::read(self.record_path(index)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(error),
            Err(failure) if failure.kind() == ErrorKind::NotFound => Ok(None),
            Err(failure) => Err(error(failure)),
        }
    }

    pub fn save(&self, index: i64, record: &FrameRecord) -> Result<(), String> {
        atomic_write(
            &self.record_path(index),
            &serde_json::to_vec(record).map_err(error)?,
        )
    }

    pub fn stage_frame(&self, png: &[u8]) -> Result<FrameRecord, String> {
        let path = self.stage();
        let expected = digest::of_bytes(png);
        let partial = path.with_extension("partial");
        write_synced(&partial, png)?;
        image_png::verify(File::open(&partial).map_err(error)?)?;
        if digest::of_file_path(&partial)? != expected {
            return Err("The staged PNG failed local readback.".into());
        }
        rename_synced(&partial, &path)?;
        Ok(FrameRecord {
            digest: expected,
            row: None,
            published: false,
        })
    }

    pub fn stage_matches(&self, record: &FrameRecord) -> Result<bool, String> {
        let path = self.stage();
        Ok(path.exists() && digest::of_file_path(&path)? == record.digest)
    }

    pub fn require_space(
        plan: &Plan,
        remaining: i64,
        local: u64,
        destination: u64,
    ) -> Result<(), String> {
        let (private, output) = plan.space_for(remaining)?;
        if local < private
            || destination < output
            || local.min(destination) < private.saturating_add(output)
        {
            return Err(format!(
                "Insufficient storage for PNG export. Allow up to {} bytes for staging and remaining frames.",
                private.saturating_add(output)
            ));
        }
        Ok(())
    }

    pub fn clear_stage(&self) -> Result<(), String> {
        match fs::remove_file(self.stage()) {
            Ok(()) => Ok(()),
            Err(failure) if failure.kind() == ErrorKind::NotFound => Ok(()),
            Err(failure) => Err(error(failure)),
        }
    }

    fn record_path(&self, index: i64) -> PathBuf {
        self.directory.join(format!("{index}.json"))
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let partial = path.with_extension("partial");
    write_synced(&partial, bytes)?;
    rename_synced(&partial, path)
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(error)?;
    let mut writer = std::io::BufWriter::new(file);
    writer.write_all(bytes).map_err(error)?;
    writer.flush().map_err(error)?;
    writer.get_ref().sync_all().map_err(error)
}

fn rename_synced(source: &Path, target: &Path) -> Result<(), String> {
    fs::rename(source, target).map_err(error)?;
    let parent = target
        .parent()
        .ok_or("The checkpoint directory is missing.")?;
    File::open(parent)
        .and_then(|file| file.sync_all())
        .map_err(error)
}

fn error(failure: impl std::fmt::Display) -> String {
    format!("Image export checkpoint: {failure}")
}
