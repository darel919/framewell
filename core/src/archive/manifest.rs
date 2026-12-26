use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::Failure;

pub const ARCHIVE_VERSION: u32 = 1;
pub const MANIFEST_NAME: &str = "manifest.json";
pub const PROJECT_NAME: &str = "project.json";
const MEDIA_DIRECTORY: &str = "media";
const LUT_DIRECTORY: &str = "luts";
const MAX_INDEX_DIGITS: usize = 9;
const MAX_EXTENSION_LENGTH: usize = 8;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    Project,
    Media,
    Lut,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub path: String,
    pub kind: EntryKind,
    pub source: Option<String>,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Extracted {
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    archive_version: u32,
    entries: Vec<Entry>,
}

pub fn media_path(index: usize, source_name: &str) -> String {
    format!("{MEDIA_DIRECTORY}/{index}{}", extension_of(source_name))
}

pub fn lut_path(index: usize, source_name: &str) -> String {
    format!("{LUT_DIRECTORY}/{index}{}", extension_of(source_name))
}

pub fn is_known(path: &str) -> bool {
    path == PROJECT_NAME || is_numbered(path, MEDIA_DIRECTORY) || is_numbered(path, LUT_DIRECTORY)
}

pub fn encode(entries: Vec<Entry>) -> Result<String, String> {
    let manifest = Manifest {
        archive_version: ARCHIVE_VERSION,
        entries,
    };
    serde_json::to_string(&manifest).map_err(|error| error.to_string())
}

pub fn verify(
    manifest: Option<&str>,
    extracted: &BTreeMap<String, Extracted>,
) -> Result<Vec<Entry>, Failure> {
    let text = manifest.ok_or(Failure::NotAnArchive)?;
    let manifest: Manifest = serde_json::from_str(text).map_err(|_| Failure::InvalidManifest)?;
    if manifest.archive_version > ARCHIVE_VERSION {
        return Err(Failure::NewerVersion);
    }
    if manifest.archive_version != ARCHIVE_VERSION {
        return Err(Failure::InvalidManifest);
    }
    check_listing(&manifest.entries)?;
    check_extracted(&manifest.entries, extracted)?;
    Ok(manifest.entries)
}

fn check_listing(entries: &[Entry]) -> Result<(), Failure> {
    let paths: BTreeSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    if paths.len() != entries.len() {
        return Err(Failure::InvalidManifest);
    }
    let projects = entries
        .iter()
        .filter(|entry| entry.kind == EntryKind::Project);
    if projects.count() != 1 {
        return Err(Failure::MissingProject);
    }
    for entry in entries {
        if !accepts(entry.kind, &entry.path) {
            return Err(Failure::UnsafeEntry);
        }
        if entry.kind != EntryKind::Project && entry.source.is_none() {
            return Err(Failure::InvalidManifest);
        }
    }
    Ok(())
}

fn check_extracted(
    entries: &[Entry],
    extracted: &BTreeMap<String, Extracted>,
) -> Result<(), Failure> {
    let listed: BTreeSet<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    if extracted.keys().any(|path| !listed.contains(path.as_str())) {
        return Err(Failure::UnlistedEntry);
    }
    for entry in entries {
        let copied = extracted.get(&entry.path).ok_or(Failure::MissingEntry)?;
        let intact = copied.size_bytes == entry.size_bytes
            && copied.sha256.eq_ignore_ascii_case(&entry.sha256);
        if !intact {
            return Err(Failure::HashMismatch);
        }
    }
    Ok(())
}

fn accepts(kind: EntryKind, path: &str) -> bool {
    match kind {
        EntryKind::Project => path == PROJECT_NAME,
        EntryKind::Media => is_numbered(path, MEDIA_DIRECTORY),
        EntryKind::Lut => is_numbered(path, LUT_DIRECTORY),
    }
}

fn is_numbered(path: &str, directory: &str) -> bool {
    let Some(name) = path
        .strip_prefix(directory)
        .and_then(|rest| rest.strip_prefix('/'))
    else {
        return false;
    };
    let (index, extension) = match name.split_once('.') {
        Some((index, extension)) => (index, Some(extension)),
        None => (name, None),
    };
    let index_fits = (1..=MAX_INDEX_DIGITS).contains(&index.len())
        && index.bytes().all(|byte| byte.is_ascii_digit());
    let extension_fits = extension.is_none_or(|extension| {
        (1..=MAX_EXTENSION_LENGTH).contains(&extension.len())
            && extension
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    });
    index_fits && extension_fits
}

fn extension_of(source_name: &str) -> String {
    let Some((_, extension)) = source_name.rsplit_once('.') else {
        return String::new();
    };
    let cleaned: String = extension
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        .take(MAX_EXTENSION_LENGTH)
        .collect();
    if cleaned.is_empty() {
        cleaned
    } else {
        format!(".{cleaned}")
    }
}
