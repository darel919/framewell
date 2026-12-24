use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use framewell_core::model::{FORMAT_VERSION, Project};
use framewell_core::store::{ProjectStore, StoreError};
use serde_json::json;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("framewell-store-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn named(name: &str) -> Project {
    Project {
        name: name.into(),
        ..Project::default()
    }
}

#[test]
fn corrupt_project_restores_newest_valid_backup() {
    let dir = scratch("corrupt");
    let mut store = ProjectStore::create(&dir, &named("first")).expect("create");
    store.backup_interval = Duration::ZERO;
    store.save(&named("second")).expect("save");

    let project_file = dir.join("project.json");
    let tampered = fs::read_to_string(&project_file)
        .expect("read")
        .replace("\"second\"", "\"tampered\"");
    fs::write(&project_file, tampered).expect("tamper");

    let (_, project, report) = ProjectStore::open(&dir).expect("open");
    assert_eq!(project.name, "second");
    assert!(report.restored_from_backup);
    assert!(!report.read_only);
    let kept = fs::read_to_string(dir.join("project.corrupt")).expect("corrupt copy kept");
    assert!(kept.contains("tampered"));

    let (_, _, reopened) = ProjectStore::open(&dir).expect("reopen");
    assert!(!reopened.restored_from_backup);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn newer_format_opens_read_only_and_never_writes() {
    let dir = scratch("newer");
    ProjectStore::create(&dir, &named("future")).expect("create");

    let mut value = serde_json::to_value(named("future")).expect("project value");
    value["futureField"] = json!(true);
    let body = serde_json::to_vec(&value).expect("project bytes");
    let envelope = json!({
        "crc": crc32fast::hash(&body),
        "formatVersion": FORMAT_VERSION + 1,
        "project": value,
    });
    let project_file = dir.join("project.json");
    fs::write(
        &project_file,
        serde_json::to_vec(&envelope).expect("envelope"),
    )
    .expect("write newer file");
    let before = fs::read(&project_file).expect("read newer file");

    let (mut store, project, report) = ProjectStore::open(&dir).expect("open");
    assert_eq!(project.name, "future");
    assert!(report.read_only);
    assert!(matches!(store.save(&project), Err(StoreError::ReadOnly)));
    assert_eq!(fs::read(&project_file).expect("reread"), before);
    let _ = fs::remove_dir_all(&dir);
}
