use std::fs;
use std::path::PathBuf;

use framewell_core::model::{Clip, FORMAT_VERSION, Project, SourceProfile};
use framewell_core::store::ProjectStore;
use serde_json::{Value, json};

const V4: &str = include_str!("fixtures/project_v4.json");

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("framewell-v4-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn stage(name: &str, body: &Value) -> PathBuf {
    let dir = scratch(name);
    fs::create_dir_all(&dir).expect("create store dir");
    let crc = crc32fast::hash(&serde_json::to_vec(body).expect("body bytes"));
    let envelope = json!({ "crc": crc, "formatVersion": 4, "project": body });
    let bytes = serde_json::to_vec(&envelope).expect("envelope bytes");
    fs::write(dir.join("project.json"), bytes).expect("write v4 project");
    dir
}

fn to_value(project: &Project) -> Value {
    let text = serde_json::to_string(project).expect("project encodes");
    serde_json::from_str(&text).expect("encoded project is JSON")
}

fn fixture() -> Value {
    serde_json::from_str(V4).expect("fixture is JSON")
}

#[test]
fn a_v4_project_opens_as_the_current_format_without_changing_its_content() {
    let legacy = fixture();
    let dir = stage("content", &legacy);

    let (_, project, report) = ProjectStore::open(&dir).expect("v4 project opens");

    assert!(!report.read_only);
    let mut expected = legacy.clone();
    expected["formatVersion"] = json!(FORMAT_VERSION);
    for sequence in expected["sequences"].as_array_mut().expect("sequences") {
        sequence["colourPolicy"] = json!({
            "version": 1, "intent": "automatic", "legacy": true, "legacyGradeDomain": true,
        });
    }
    assert_eq!(to_value(&project), expected);
    let on_disk: Value =
        serde_json::from_slice(&fs::read(dir.join("project.json")).expect("read project"))
            .expect("envelope is JSON");
    assert_eq!(on_disk["formatVersion"], json!(FORMAT_VERSION));
    assert!(dir.join("project.v4.json").is_file());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn every_clip_of_a_v4_project_opens_on_auto_with_no_colour_tags() {
    let dir = stage("profile", &fixture());

    let (_, project, _) = ProjectStore::open(&dir).expect("v4 project opens");

    let clips: Vec<&Clip> = project
        .all_tracks()
        .flat_map(|track| &track.clips)
        .collect();
    assert!(!clips.is_empty());
    assert!(
        clips
            .iter()
            .all(|clip| clip.source_profile == SourceProfile::Auto)
    );
    assert!(project.media.iter().all(|media| media.colour.is_none()));
    let _ = fs::remove_dir_all(&dir);
}
