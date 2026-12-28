use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::model::{FORMAT_VERSION, Project, validate};

use super::error::StoreError;
use super::file;
use super::held;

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
    format_version(bytes).is_some_and(|version| version > FORMAT_VERSION)
}

pub fn unsupported_older_version(bytes: &[u8]) -> Option<StoreError> {
    let found = format_version(bytes)
        .filter(|version| *version < FORMAT_VERSION)
        .or_else(|| {
            serde_json::from_slice::<Value>(bytes)
                .ok()?
                .get("project")?
                .get("formatVersion")?
                .and_then(as_u32)
                .filter(|version| *version < FORMAT_VERSION)
        })?;
    Some(StoreError::UnsupportedVersion {
        found,
        supported: FORMAT_VERSION,
    })
}

fn format_version(bytes: &[u8]) -> Option<u32> {
    serde_json::from_slice::<Header>(bytes)
        .ok()
        .map(|header| header.format_version)
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "formatVersion")]
    format_version: u32,
}

fn decode(bytes: Vec<u8>) -> Result<Envelope, StoreError> {
    let (format_version, mut value) = split(&bytes)?;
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
    if format_version > FORMAT_VERSION {
        return Ok(());
    }
    if project.format_version != FORMAT_VERSION {
        return Err(StoreError::UnsupportedVersion {
            found: project.format_version,
            supported: FORMAT_VERSION,
        });
    }
    if let Some(reason) = unsupported_policy(project) {
        return Err(StoreError::UnsupportedPolicy(reason));
    }
    validate(project).map_err(StoreError::Corrupt)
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
    let format_version = envelope
        .get("formatVersion")
        .and_then(as_u32)
        .ok_or(StoreError::Corrupt("missing or invalid formatVersion"))?;
    if format_version < FORMAT_VERSION {
        return Err(StoreError::UnsupportedVersion {
            found: format_version,
            supported: FORMAT_VERSION,
        });
    }
    let crc = envelope
        .get("crc")
        .and_then(as_u32)
        .ok_or(StoreError::Corrupt("missing or invalid crc"))?;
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
