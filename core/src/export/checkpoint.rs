use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    pub bytes: i64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub key: String,
    #[serde(default)]
    pub sources: String,
    #[serde(default)]
    pub chunks: BTreeMap<usize, FileRecord>,
    #[serde(default)]
    pub audio: Option<FileRecord>,
}

impl Manifest {
    fn fresh(key: &str, sources: &str) -> Self {
        Self {
            key: key.to_owned(),
            sources: sources.to_owned(),
            chunks: BTreeMap::new(),
            audio: None,
        }
    }
}

pub fn open(stored: Option<&str>, key: &str, sources: &str) -> Result<String, String> {
    let manifest = stored
        .and_then(|text| serde_json::from_str::<Manifest>(text).ok())
        .filter(|manifest| manifest.key == key && manifest.sources == sources)
        .unwrap_or_else(|| Manifest::fresh(key, sources));
    render(&manifest)
}

pub fn has(
    manifest: &str,
    chunk: Option<usize>,
    file: Option<&FileRecord>,
) -> Result<bool, String> {
    let manifest = parse(manifest)?;
    let record = match chunk {
        Some(index) => manifest.chunks.get(&index),
        None => manifest.audio.as_ref(),
    };
    Ok(record
        .zip(file)
        .is_some_and(|(record, file)| record == file))
}

pub fn record(
    manifest: &str,
    chunk: Option<usize>,
    file: Option<FileRecord>,
) -> Result<String, String> {
    let mut manifest = parse(manifest)?;
    let file = file.ok_or("checkpoint file is missing")?;
    match chunk {
        Some(index) => {
            manifest.chunks.insert(index, file);
        }
        None => manifest.audio = Some(file),
    }
    render(&manifest)
}

fn parse(text: &str) -> Result<Manifest, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

fn render(manifest: &Manifest) -> Result<String, String> {
    serde_json::to_string(manifest).map_err(|e| e.to_string())
}
