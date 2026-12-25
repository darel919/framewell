mod limits;
mod manifest;
mod project;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::{Value, json};

pub use limits::{Ceiling, Limits, allow_entry, allow_source};
pub use manifest::{Entry, EntryKind, Extracted, encode, verify};
pub use project::{planned_sources, rebase};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    AllowEntry {
        name: String,
        seen: Vec<String>,
        copied_bytes: u64,
    },
    AllowSource {
        count: usize,
        copied_bytes: u64,
    },
    Manifest {
        entries: Vec<Entry>,
    },
    Verify {
        manifest: Option<String>,
        extracted: BTreeMap<String, Extracted>,
    },
    Plan {
        directory: PathBuf,
    },
    Rebase {
        directory: PathBuf,
        directory_uri: String,
        entries: Vec<Entry>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    NotAnArchive,
    InvalidManifest,
    NewerVersion,
    UnsafeEntry,
    UnlistedEntry,
    MissingEntry,
    HashMismatch,
    TooManyEntries,
    MissingProject,
    ProjectReadOnly,
}

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotAnArchive => "notAnArchive",
            Self::InvalidManifest => "invalidManifest",
            Self::NewerVersion => "newerVersion",
            Self::UnsafeEntry => "unsafeEntry",
            Self::UnlistedEntry => "unlistedEntry",
            Self::MissingEntry => "missingEntry",
            Self::HashMismatch => "hashMismatch",
            Self::TooManyEntries => "tooManyEntries",
            Self::MissingProject => "missingProject",
            Self::ProjectReadOnly => "projectReadOnly",
        }
    }
}

impl From<Failure> for String {
    fn from(failure: Failure) -> Self {
        failure.code().to_owned()
    }
}

pub fn call(request: Request) -> Result<Value, String> {
    let limits = Limits::default();
    Ok(match request {
        Request::AllowEntry {
            name,
            seen,
            copied_bytes,
        } => json!(allow_entry(&limits, &name, &seen, copied_bytes)?),
        Request::AllowSource {
            count,
            copied_bytes,
        } => json!(allow_source(&limits, count, copied_bytes)?),
        Request::Manifest { entries } => json!(encode(entries)?),
        Request::Verify {
            manifest,
            extracted,
        } => json!(verify(manifest.as_deref(), &extracted)?),
        Request::Plan { directory } => json!(planned_sources(&directory)?),
        Request::Rebase {
            directory,
            directory_uri,
            entries,
        } => json!(rebase(&directory, &directory_uri, &entries)?),
    })
}
