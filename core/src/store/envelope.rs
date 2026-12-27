use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::model::{FORMAT_VERSION, Project, validate};

use super::error::StoreError;
use super::file;
use super::held;
use super::migrate::migrate;

pub struct Envelope {
    pub bytes: Vec<u8>,
    pub project: Project,
    pub format_version: u32,
}

pub fn load(path: &Path) -> Result<Envelope, StoreError> {
    decode(file::read_capped(path)?)
}

pub fn encode(project: &Project) -> Result<Vec<u8>, StoreError> {
    validate(project).map_err(StoreError::Invalid)?;
    let mut value = serde_json::to_value(project)?;
    held::restore(&mut value, project);
    if let Value::Object(fields) = &mut value {
        fields.remove("held");
        fields.insert("formatVersion".into(), Value::from(FORMAT_VERSION));
    }
    let body = serde_json::to_vec(&value)?;
    let crc = crc32fast::hash(&body);
    let mut bytes =
        format!("{{\"crc\":{crc},\"formatVersion\":{FORMAT_VERSION},\"project\":").into_bytes();
    bytes.extend_from_slice(&body);
    bytes.push(b'}');
    Ok(bytes)
}

pub fn saved_by_newer(bytes: &[u8]) -> bool {
    serde_json::from_slice::<Header>(bytes)
        .is_ok_and(|header| header.format_version > FORMAT_VERSION)
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "formatVersion")]
    format_version: u32,
}

fn decode(bytes: Vec<u8>) -> Result<Envelope, StoreError> {
    let (format_version, value) = split(&bytes)?;
    let mut value = migrate(value, format_version);
    let held = held::extract(&mut value);
    let mut project: Project = serde_json::from_value(value).map_err(StoreError::Schema)?;
    project.held = held;
    ensure_valid(&project, format_version)?;
    Ok(Envelope {
        bytes,
        project,
        format_version,
    })
}

fn ensure_valid(project: &Project, format_version: u32) -> Result<(), StoreError> {
    if let Some(reason) = unsupported_policy(project) {
        return Err(StoreError::UnsupportedPolicy(reason));
    }
    if format_version > FORMAT_VERSION {
        return Ok(());
    }
    validate(project).map_err(|reason| {
        if format_version < FORMAT_VERSION {
            StoreError::Migration(reason)
        } else {
            StoreError::Corrupt(reason)
        }
    })
}

fn unsupported_policy(project: &Project) -> Option<String> {
    project.sequences.iter().find_map(|sequence| {
        sequence
            .colour_policy
            .unsupported_reason()
            .map(|reason| format!("sequence {}: {reason}", sequence.id))
    })
}

fn split(bytes: &[u8]) -> Result<(u32, Value), StoreError> {
    let mut envelope: Value = serde_json::from_slice(bytes)?;
    let crc = envelope
        .get("crc")
        .and_then(as_u32)
        .ok_or(StoreError::Corrupt("missing or invalid crc"))?;
    let format_version = envelope
        .get("formatVersion")
        .and_then(as_u32)
        .ok_or(StoreError::Corrupt("missing or invalid formatVersion"))?;
    let project = envelope
        .get_mut("project")
        .map(Value::take)
        .ok_or(StoreError::Corrupt("missing project"))?;
    if crc32fast::hash(&serde_json::to_vec(&project)?) != crc {
        return Err(StoreError::Corrupt("crc mismatch"));
    }
    Ok((format_version, project))
}

fn as_u32(value: &Value) -> Option<u32> {
    value.as_u64().and_then(|number| u32::try_from(number).ok())
}
