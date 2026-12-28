use std::fs;
use std::path::{Path, PathBuf};

use framewell_core::model::{FORMAT_VERSION, Project};
use framewell_core::store::{ProjectStore, StoreError};
use serde_json::{Value, json};

const V1: &str = include_str!("fixtures/project_v1.json");
const V2: &str = include_str!("fixtures/project_v2.json");
const V3: &str = include_str!("fixtures/project_v3.json");

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("framewell-migration-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn fixture(text: &str) -> Value {
    serde_json::from_str(text).expect("fixture is JSON")
}

fn envelope(format_version: u32, body: &Value) -> Vec<u8> {
    let crc = crc32fast::hash(&serde_json::to_vec(body).expect("body bytes"));
    serde_json::to_vec(&json!({
        "crc": crc,
        "formatVersion": format_version,
        "project": body,
    }))
    .expect("envelope bytes")
}

fn stage(name: &str, body: &Value, format_version: u32) -> (PathBuf, Vec<u8>) {
    let dir = scratch(name);
    fs::create_dir_all(&dir).expect("create store dir");
    let bytes = envelope(format_version, body);
    fs::write(dir.join("project.json"), &bytes).expect("write legacy project");
    (dir, bytes)
}

fn to_value<T: serde::Serialize>(value: &T) -> Value {
    let text = serde_json::to_string(value).expect("value encodes");
    serde_json::from_str(&text).expect("encoded value is JSON")
}

fn on_disk_format(dir: &Path) -> Value {
    let bytes = fs::read(dir.join("project.json")).expect("read project");
    let envelope: Value = serde_json::from_slice(&bytes).expect("envelope is JSON");
    envelope["formatVersion"].clone()
}

fn assert_migrated(project: &Project, legacy: &Value) {
    assert_eq!(project.format_version, FORMAT_VERSION);
    assert_eq!(project.active_sequence_id, "sequence-main");
    let ids: Vec<&str> = project.sequences.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["sequence-main", "sequence-edit"]);

    assert_eq!(to_value(&project.media), legacy["media"]);
    assert_eq!(to_value(&project.sequences[0].tracks), legacy["tracks"]);
    assert_eq!(to_value(&project.sequences[0].markers), legacy["markers"]);
    assert_eq!(
        to_value(&project.sequences[1].tracks),
        legacy["sequences"][0]["tracks"]
    );
    assert_eq!(
        to_value(&project.sequences[1].markers),
        legacy["sequences"][0]["markers"]
    );
    assert_eq!(json!(project.next_id), legacy["nextId"]);
}

#[test]
fn legacy_projects_open_as_the_current_format_keeping_the_active_timeline_and_inactive_sequences() {
    for (version, text) in [(1, V1), (2, V2)] {
        let legacy = fixture(text);
        let (dir, original) = stage(&format!("legacy-v{version}"), &legacy, version);

        let (_, project, report) = ProjectStore::open(&dir).expect("legacy project opens");

        assert!(!report.read_only);
        assert_migrated(&project, &legacy);
        assert_eq!(on_disk_format(&dir), json!(FORMAT_VERSION));
        let kept = fs::read(dir.join(format!("project.v{version}.json"))).expect("original kept");
        assert_eq!(kept, original);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn an_existing_original_is_never_overwritten_by_a_later_migration() {
    let legacy = fixture(V2);
    let (dir, original) = stage("kept-original", &legacy, 2);
    fs::write(dir.join("project.v2.json"), b"earlier original").expect("write earlier original");

    let (_, project, _) = ProjectStore::open(&dir).expect("legacy project opens");

    assert_migrated(&project, &legacy);
    assert_eq!(
        fs::read(dir.join("project.v2.json")).expect("read earlier original"),
        b"earlier original"
    );
    assert_eq!(
        fs::read(dir.join("project.v2-2.json")).expect("read kept original"),
        original
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn legacy_project_failing_validation_is_refused_and_left_untouched() {
    let mut legacy = fixture(V2);
    legacy["sequences"][0]["id"] = json!("sequence-main");
    let (dir, original) = stage("invalid-legacy", &legacy, 2);

    assert!(matches!(
        ProjectStore::open(&dir),
        Err(StoreError::Migration(_))
    ));
    assert_eq!(fs::read(dir.join("project.json")).expect("read"), original);
    assert!(!dir.join("project.v2.json").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_v3_project_migrates_without_changing_any_clip() {
    let legacy = fixture(V3);
    let (dir, original) = stage("legacy-v3", &legacy, 3);

    let (_, project, report) = ProjectStore::open(&dir).expect("v3 project opens");

    assert!(!report.read_only);
    assert_eq!(project.format_version, FORMAT_VERSION);
    let mut expected = legacy.clone();
    expected["formatVersion"] = json!(FORMAT_VERSION);
    for sequence in expected["sequences"].as_array_mut().expect("sequences") {
        sequence["colourPolicy"] = json!({
            "version": 1, "intent": "automatic", "legacy": true, "legacyGradeDomain": true,
        });
    }
    assert_eq!(to_value(&project), expected);
    assert_eq!(on_disk_format(&dir), json!(FORMAT_VERSION));
    let kept = fs::read(dir.join("project.v3.json")).expect("original kept");
    assert_eq!(kept, original);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_queued_legacy_snapshot_can_be_loaded_twice_with_the_same_original_bytes() {
    let legacy = fixture(V3);
    let (dir, original) = stage("queued-v3", &legacy, 3);
    let path = dir.join("project.json");
    let request = json!({"op": "loadSnapshot", "path": path});
    let first = framewell_core::export::call(request.clone()).expect("legacy snapshot loads");
    let resumed = framewell_core::export::call(request).expect("legacy snapshot reloads");

    assert_eq!(first["sequences"][0]["colourPolicy"]["legacy"], true);
    assert_eq!(resumed, first);
    assert_eq!(fs::read(&path).expect("snapshot bytes"), original);
    assert!(!dir.join("project.v3.json").exists());

    let route = framewell_core::export::call(json!({
        "op": "renderRoute", "project": resumed, "software": true, "audioOnly": false,
        "range": {"startUs": 9_500_000, "endUs": 10_000_000},
        "preset": {"id": "sdr", "videoMime": "video/avc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 25, "den": 1}, "hdr": false, "shortEdge": 1080},
        "encoders": [{"name": "h264", "formats": [21], "profiles": [8]}],
    }))
    .expect("legacy export routes");
    assert_eq!(route["unavailable"], true, "{}", route["problem"]);
    assert_eq!(route["problemCode"], "contentUnsupported");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn graphics_white_defaults_in_an_older_project_and_round_trips_as_an_undoable_edit() {
    use framewell_core::edit::{Command, History, TimelineEdit, apply};
    use framewell_core::model::{FIRST_SEQUENCE_ID, Sequence};
    use framewell_core::render::cache_identity::{CacheStage, Derivation, derived_key};

    let derivation = Derivation {
        target: "pq",
        display_adaptation: None,
        graph_revision: 1,
        backend_precision: "f32",
        lut_digest: None,
        codec: "avc-high-8",
    };
    let key =
        |sequence: &Sequence| derived_key(sequence, 0, CacheStage::Program, &derivation).unwrap();
    let mut old = to_value(&Project::default());
    old["sequences"][0]["colourPolicy"] = json!({"intent": "pq"});
    let (dir, _) = stage("graphics-white", &old, 6);
    let (mut store, mut project, _) = ProjectStore::open(&dir).unwrap();
    let before = project.sequence(FIRST_SEQUENCE_ID).unwrap().clone();
    assert_eq!(before.colour_policy.graphics_white_nits(), 203);
    let command = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetGraphicsWhite { nits: 300 },
    );
    let mut history = History::new(4);
    history.record(command.undo_scope().unwrap(), project.clone());
    apply(&mut project, command).unwrap();
    store.save(&project).unwrap();
    let (_, saved, _) = ProjectStore::open(&dir).unwrap();
    let sequence = saved.sequence(FIRST_SEQUENCE_ID).unwrap();
    assert_eq!(sequence.colour_policy.graphics_white_nits(), 300);
    assert!(sequence.revision > before.revision);
    assert_ne!(
        key(&before),
        key(&Sequence {
            revision: before.revision,
            ..sequence.clone()
        })
    );
    let step = history
        .prepare_undo(&project, FIRST_SEQUENCE_ID)
        .unwrap()
        .unwrap();
    let undone = history.commit(step);
    let policy = &undone.sequence(FIRST_SEQUENCE_ID).unwrap().colour_policy;
    assert_eq!(policy.graphics_white_nits(), 203);
    assert!(to_value(policy).get("graphicsWhiteNits").is_none());
    let step = history
        .prepare_redo(&undone, FIRST_SEQUENCE_ID)
        .unwrap()
        .unwrap();
    let redone = history.commit(step);
    assert_eq!(
        redone
            .sequence(FIRST_SEQUENCE_ID)
            .unwrap()
            .colour_policy
            .graphics_white_nits(),
        300
    );
    let _ = fs::remove_dir_all(&dir);
}
