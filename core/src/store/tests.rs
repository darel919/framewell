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

    let Err(error) = ProjectStore::open(&directory.0) else {
        panic!("malformed project should be rejected");
    };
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

fn source_colour_project() -> Project {
    let mut value = default_project_value();
    value["media"] = json!([{
        "id": "media-colour",
        "uri": "file:///source.mov",
        "kind": "video",
        "videoTracks": [
            {"index": 0, "mime": "video/avc", "width": 1920, "height": 1080},
            {"index": 2, "mime": "video/hevc", "width": 3840, "height": 2160}
        ],
        "selectedVideoTrackIndex": 2,
        "colourEvidence": {
            "trackIndex": 2,
            "mime": "video/hevc",
            "dynamicHdr": "hdr10Plus",
            "streamId": 7,
            "container": [{
                "signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false},
                "bitDepth": 10,
                "subsampling": "4:2:0",
                "staticMetadata": true,
                "dynamicMetadata": true
            }],
            "codec": [{"signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false}, "bitDepth": 10}],
            "androidFormat": {"signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false}, "bitDepth": 10},
            "decoder": {
                "output": {"signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false}, "bitDepth": 10},
                "pixelFormat": 54,
                "transformations": ["none"]
            }
        },
        "inputOverride": {"signal": {"primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false}},
        "acceptedInput": {"signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false}},
        "sourceRevision": 4,
        "probedFingerprint": "source-fingerprint-v4"
    }]);
    value["sequences"][0]["colourPolicy"] = json!({
        "version": 2,
        "intent": "automatic",
        "automaticMaster": "pq",
        "originMediaId": "media-colour",
        "graphicsWhiteNits": 300
    });
    value["sequences"][0]["tracks"] = json!([{
        "id": "track-colour",
        "kind": "video",
        "clips": [{
            "id": "clip-colour",
            "mediaId": "media-colour",
            "durationUs": 1000000,
            "inputOverride": {"signal": {"primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false}}
        }]
    }]);
    serde_json::from_value(value).expect("source colour project")
}

fn workspace_key(snapshot_sha256: &str) -> String {
    crate::export::call(json!({
        "op": "queueAdmit",
        "busy": false,
        "draft": {
            "sequenceId": "sequence-main",
            "snapshotSha256": snapshot_sha256,
            "preset": {
                "id": "sdr",
                "videoMime": "video/avc",
                "videoBitrate": 12000000,
                "frameRate": {"num": 30, "den": 1},
                "hdr": false,
                "shortEdge": 1080
            },
            "audioOnly": false,
            "startUs": null,
            "endUs": null
        }
    }))
    .expect("export admission")["workspaceKey"]
        .as_str()
        .expect("snapshot-scoped workspace key")
        .to_owned()
}

fn open_checkpoint(stored: Option<&str>, key: &str) -> String {
    crate::export::call(json!({
        "op": "checkpointOpen",
        "stored": stored,
        "key": key,
        "sources": "file:///source.mov:4096:1234"
    }))
    .expect("open checkpoint manifest")
    .as_str()
    .expect("checkpoint manifest")
    .to_owned()
}

fn record_checkpoint(manifest: &str) -> String {
    crate::export::call(json!({
        "op": "checkpointRecord",
        "manifest": manifest,
        "chunk": 0,
        "file": {"bytes": 12, "sha256": "a".repeat(64)}
    }))
    .expect("record checkpoint")
    .as_str()
    .expect("recorded checkpoint manifest")
    .to_owned()
}

#[test]
fn source_colour_policy_survives_snapshot_reload_and_scopes_checkpoints() {
    let directory = StoreDirectory::new();
    let project = source_colour_project();
    ProjectStore::create(&directory.0, &project).expect("save source colour project");

    let snapshot_path = directory.0.join("project.json");
    let snapshot = super::load_snapshot(&snapshot_path).expect("load immutable snapshot");
    assert_eq!(snapshot, project);

    let snapshot_sha256 = crate::export::digest::of_bytes(
        &fs::read(&snapshot_path).expect("read persisted snapshot bytes"),
    );
    let key = workspace_key(&snapshot_sha256);
    let recorded = record_checkpoint(&open_checkpoint(None, &key));
    let reopened = serde_json::from_str::<Value>(&open_checkpoint(Some(&recorded), &key))
        .expect("parse matching checkpoint");
    assert!(reopened["chunks"]["0"].is_object());

    let mut changed = project;
    changed.sequences[0].tracks[0].clips[0]
        .input_override
        .as_mut()
        .expect("clip input interpretation")
        .signal
        .transfer = Some(18);
    let changed_bytes = super::envelope::encode(&changed).expect("encode changed policy snapshot");
    let changed_key = workspace_key(&crate::export::digest::of_bytes(&changed_bytes));
    assert_ne!(changed_key, key);
    let fresh = serde_json::from_str::<Value>(&open_checkpoint(Some(&recorded), &changed_key))
        .expect("parse changed-policy checkpoint");
    assert!(
        fresh["chunks"]
            .as_object()
            .is_some_and(|chunks| chunks.is_empty())
    );
}
