use super::checkpoint::{Checkpoints, FrameRecord};
use crate::export::{digest, image_plan::Plan};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::path::Path;

#[derive(Serialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum Command<'a> {
    Space,
    Frames { completed: i64, total: i64 },
    Find { name: &'a str },
    Create { name: &'a str },
    Row { uri: &'a str },
    Copy { uri: &'a str, path: &'a Path },
    Rename { uri: &'a str, name: &'a str },
    Publish { uri: &'a str },
    Discard { uri: &'a str },
}

pub(crate) trait Storage {
    fn call(&self, command: Command<'_>) -> Result<Value, String>;
    fn digest(&self, uri: &str) -> Result<String, String>;
}

#[derive(Deserialize)]
struct Row {
    name: String,
    pending: bool,
}

#[derive(Deserialize)]
struct Space {
    local: u64,
    destination: u64,
}

pub(crate) struct Delivery<'a> {
    pub directory: &'a Path,
    pub identity: &'a str,
    pub job: &'a str,
    pub plan: &'a Plan,
    pub storage: &'a dyn Storage,
}

impl Delivery<'_> {
    pub fn run(
        &self,
        mut render: impl FnMut(i64) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        let checkpoints = Checkpoints::open(self.directory, self.identity)?;
        self.progress(0)?;
        let (start, record) = self.resume_at(&checkpoints)?;
        if start == self.plan.count() {
            return checkpoints.clear_stage();
        }
        let space: Space = call(self.storage, Command::Space)?;
        Checkpoints::require_space(
            self.plan,
            self.plan.count() - start,
            space.local,
            space.destination,
        )?;
        let mut resumed = record;
        for index in start..self.plan.count() {
            let (time, name) = self.plan.frame(index)?;
            let record = stage(&checkpoints, resumed.take(), time, &mut render)?;
            self.publish_frame(&checkpoints, index, record, &name)?;
            checkpoints.clear_stage()?;
            self.progress(index + 1)?;
        }
        Ok(())
    }

    fn resume_at(&self, files: &Checkpoints<'_>) -> Result<(i64, Option<FrameRecord>), String> {
        for index in 0..self.plan.count() {
            let record = files.record(index)?;
            let Some(record) = record else {
                return Ok((index, None));
            };
            let (_, name) = self.plan.frame(index)?;
            if self.verify_published(&record, &name)? {
                if !record.published {
                    files.save(
                        index,
                        &FrameRecord {
                            published: true,
                            ..record
                        },
                    )?;
                }
                self.progress(index + 1)?;
            } else if record.published {
                return Err(format!("{name}: a published PNG is missing or has moved."));
            } else {
                return Ok((index, Some(record)));
            }
        }
        Ok((self.plan.count(), None))
    }

    fn verify_published(&self, record: &FrameRecord, name: &str) -> Result<bool, String> {
        let Some(uri) = record.row.as_deref() else {
            return Ok(false);
        };
        let Some(row) = call::<Option<Row>>(self.storage, Command::Row { uri })? else {
            return Ok(false);
        };
        if row.pending {
            return Ok(false);
        }
        verify(self.storage, uri, &row, name, &record.digest, false)?;
        Ok(true)
    }

    fn publish_frame(
        &self,
        files: &Checkpoints<'_>,
        index: i64,
        mut record: FrameRecord,
        name: &str,
    ) -> Result<(), String> {
        files.save(index, &record)?;
        let uri = self.pending_row(index, record.row.as_deref())?;
        record.row = Some(uri.clone());
        files.save(index, &record)?;
        let row: Row = required_row(self.storage, &uri)?;
        if !row.pending {
            return Err(format!(
                "{name}: the staged document became visible before verification."
            ));
        }
        call::<()>(
            self.storage,
            Command::Copy {
                uri: &uri,
                path: &files.stage(),
            },
        )?;
        if row.name != name {
            call::<()>(self.storage, Command::Rename { uri: &uri, name })?;
        }
        let row = required_row(self.storage, &uri)?;
        verify(self.storage, &uri, &row, name, &record.digest, true)?;
        call::<()>(self.storage, Command::Publish { uri: &uri })?;
        let row = required_row(self.storage, &uri)?;
        verify(self.storage, &uri, &row, name, &record.digest, false)?;
        record.published = true;
        files.save(index, &record)
    }

    fn pending_row(&self, index: i64, previous: Option<&str>) -> Result<String, String> {
        if let Some(uri) = previous
            && call::<Option<Row>>(self.storage, Command::Row { uri })?
                .is_some_and(|row| row.pending)
        {
            return Ok(uri.to_owned());
        }
        let name = pending_name(self.job, index);
        if let Some(uri) = call(self.storage, Command::Find { name: &name })? {
            return Ok(uri);
        }
        call(self.storage, Command::Create { name: &name })
    }

    fn progress(&self, completed: i64) -> Result<(), String> {
        call(
            self.storage,
            Command::Frames {
                completed,
                total: self.plan.count(),
            },
        )
    }
}

pub(crate) fn discard(directory: &Path, job: &str, storage: &dyn Storage) -> Result<(), String> {
    let files = Checkpoints::existing(directory);
    let Some((index, record)) = files.latest()? else {
        return Ok(());
    };
    if record.published {
        return Ok(());
    }
    let name = pending_name(job, index);
    let row = match record.row {
        Some(uri) => Some(uri),
        None => call(storage, Command::Find { name: &name })?,
    };
    if let Some(uri) = row.as_deref()
        && call::<Option<Row>>(storage, Command::Row { uri })?.is_some_and(|row| row.pending)
    {
        call::<()>(storage, Command::Discard { uri })?;
    }
    Ok(())
}

fn pending_name(job: &str, index: i64) -> String {
    let identity = digest::of_text(job);
    format!("Framewell-pending-{identity}-{index}.png")
}

fn stage(
    files: &Checkpoints<'_>,
    prior: Option<FrameRecord>,
    time: i64,
    render: &mut impl FnMut(i64) -> Result<Vec<u8>, String>,
) -> Result<FrameRecord, String> {
    if let Some(prior) = prior {
        if files.stage_matches(&prior)? {
            return Ok(prior);
        }
        let rendered = files.stage_frame(&render(time)?)?;
        if prior.digest != rendered.digest {
            return Err(
                "The rerendered PNG differs from its checkpoint. The export is held.".into(),
            );
        }
        return Ok(prior);
    }
    files.stage_frame(&render(time)?)
}

fn required_row(storage: &dyn Storage, uri: &str) -> Result<Row, String> {
    call::<Option<Row>>(storage, Command::Row { uri })?
        .ok_or_else(|| "The destination PNG is missing.".into())
}

fn verify(
    storage: &dyn Storage,
    uri: &str,
    row: &Row,
    name: &str,
    digest: &str,
    pending: bool,
) -> Result<(), String> {
    if row.name != name {
        return Err(format!(
            "{name}: the destination did not reserve the exact filename. Clear the name conflict before resuming."
        ));
    }
    if row.pending != pending {
        return Err(format!(
            "{name}: the destination did not confirm the requested publication state."
        ));
    }
    verify_digest(storage, uri, digest, name)
}

fn verify_digest(storage: &dyn Storage, uri: &str, digest: &str, name: &str) -> Result<(), String> {
    if storage.digest(uri)? != digest {
        return Err(format!(
            "{name}: the destination PNG failed readback verification."
        ));
    }
    Ok(())
}

fn call<T: DeserializeOwned>(storage: &dyn Storage, command: Command<'_>) -> Result<T, String> {
    serde_json::from_value(storage.call(command)?).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
