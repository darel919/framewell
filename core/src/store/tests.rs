use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::{ProjectStore, StoreError};
use crate::model::{FORMAT_VERSION, Media, Project};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct StoreDirectory(PathBuf);

impl StoreDirectory {
    fn new() -> Self {
        let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "framewell-store-schema-{}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("test store directory");
        Self(path)
    }
}

impl Drop for StoreDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn reject_without_rewriting(project: Value) -> StoreError {
    let directory = StoreDirectory::new();
    let path = directory.0.join("project.json");
    let bytes = envelope_bytes(project);
    fs::write(&path, &bytes).expect("persist test project");

    let error = ProjectStore::open(&directory.0)
        .err()
        .expect("malformed project is rejected");
    assert_eq!(fs::read(path).expect("read preserved project"), bytes);
    error
}

fn envelope_bytes(project: Value) -> Vec<u8> {
    let body = serde_json::to_vec(&project).expect("project JSON");
    let crc = crc32fast::hash(&body);
    serde_json::to_vec(&json!({
        "crc": crc,
        "formatVersion": FORMAT_VERSION,
        "project": project
    }))
    .expect("project envelope JSON")
}

fn default_project_value() -> Value {
    serde_json::to_value(Project::default()).expect("default project JSON")
}

#[test]
fn obsolete_inner_project_version_is_rejected_without_rewriting() {
    let mut project = default_project_value();
    project["formatVersion"] = json!(FORMAT_VERSION - 1);

    let error = reject_without_rewriting(project);
    assert!(matches!(
        error,
        StoreError::UnsupportedVersion {
            found,
            supported: FORMAT_VERSION
        } if found == FORMAT_VERSION - 1
    ));
}

#[test]
fn still_evidence_without_inspection_result_is_rejected_without_rewriting() {
    let mut project = default_project_value();
    project["media"] = json!([{
        "id": "still-1",
        "uri": "content://photos/1",
        "stillEvidence": {
            "format": "jpeg",
            "profile": "srgb",
            "orientation": 1,
            "gainMap": false,
            "dynamicMetadata": false,
            "hdrUnscanned": false,
            "alpha": false
        }
    }]);

    let error = reject_without_rewriting(project);
    assert!(matches!(
        error,
        StoreError::SchemaField(field)
            if field.ends_with("stillEvidence.inspectionFailed")
    ));
}

#[test]
fn unknown_persisted_media_field_is_rejected_without_rewriting() {
    let mut project = default_project_value();
    project["media"] = json!([{
        "id": "media-1",
        "unexpectedPersistedField": true
    }]);

    let error = reject_without_rewriting(project);
    assert!(matches!(
        error,
        StoreError::SchemaField(field) if field.contains("unexpectedPersistedField")
    ));
}

#[test]
fn internal_project_payloads_keep_partial_model_defaults() {
    let project: Project = serde_json::from_value(json!({
        "media": [{
            "id": "still-1",
            "stillEvidence": {"profile": "srgb"}
        }]
    }))
    .expect("partial internal project payload");

    assert_eq!(project.format_version, FORMAT_VERSION);
    assert!(
        !project.media[0]
            .still_evidence
            .as_deref()
            .expect("partial still evidence")
            .inspection_failed
    );
    let media: Media = serde_json::from_value(json!({"id": "partial-media"}))
        .expect("partial internal media payload");
    assert_eq!(media.id, "partial-media");
}
