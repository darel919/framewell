use crate::render::fault::{Intent, Ledger, Session, publish};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    pub bytes: i64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub key: String,
    #[serde(default)]
    pub sources: String,
    #[serde(default)]
    pub chunks: BTreeMap<usize, FileRecord>,
    #[serde(default)]
    pub audio: Option<FileRecord>,
    #[serde(default, skip_serializing_if = "is_clean")]
    pub ledger: Ledger,
}

fn is_clean(ledger: &Ledger) -> bool {
    ledger.substitutions().is_empty() && ledger.dropped() == 0 && ledger.first_error().is_none()
}

impl Manifest {
    fn fresh(key: &str, sources: &str) -> Self {
        Self {
            key: key.to_owned(),
            sources: sources.to_owned(),
            chunks: BTreeMap::new(),
            audio: None,
            ledger: Ledger::default(),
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

pub fn ledger(manifest: &str) -> Result<Ledger, String> {
    parse(manifest).map(|manifest| manifest.ledger)
}

pub fn set_ledger(manifest: &str, ledger: Ledger) -> Result<String, String> {
    let mut manifest = parse(manifest)?;
    manifest.ledger = ledger;
    render(&manifest)
}

pub fn publish_gate(manifest: &str) -> Result<(), String> {
    let session = Session::resume(Intent::Export, ledger(manifest)?);
    publish(&session, || ()).map_err(|hold| hold.retry_reason().code().to_owned())
}

fn parse(text: &str) -> Result<Manifest, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

fn render(manifest: &Manifest) -> Result<String, String> {
    serde_json::to_string(manifest).map_err(|e| e.to_string())
}
