use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use framewell_core::model::{FORMAT_VERSION, Project};
use framewell_core::store::{ProjectStore, StoreError, list_backups, restore_backup};
use serde_json::json;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("framewell-recovery-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn named(name: &str) -> Project {
    Project {
        name: name.into(),
        ..Project::default()
    }
}

fn backup_ids(dir: &Path) -> Vec<u64> {
    list_backups(dir)
        .expect("list backups")
        .iter()
        .map(|backup| backup.id)
        .collect()
}

#[test]
fn restore_keeps_the_replaced_state_as_a_backup_and_skips_damaged_backups() {
    let dir = scratch("restore");
    let mut store = ProjectStore::create(&dir, &named("one")).expect("create");
    store.backup_interval = Duration::ZERO;
    store.save(&named("two")).expect("save two");
    store.save(&named("three")).expect("save three");
    fs::write(
        dir.join("backups").join("0000000001.json"),
        b"not a project",
    )
    .expect("damage the first backup");
    assert_eq!(backup_ids(&dir), vec![3, 2]);

    restore_backup(&dir, 2).expect("restore two");
    let (_, restored, _) = ProjectStore::open(&dir).expect("open restored");
    assert_eq!(restored.name, "two");
    assert_eq!(backup_ids(&dir), vec![4, 3, 2]);

    restore_backup(&dir, 4).expect("restore the replaced state");
    let (_, replaced, _) = ProjectStore::open(&dir).expect("open replaced");
    assert_eq!(replaced.name, "three");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn failed_save_leaves_the_project_and_backups_unchanged() {
    let dir = scratch("failed-save");
    let mut store = ProjectStore::create(&dir, &named("one")).expect("create");
    store.backup_interval = Duration::ZERO;
    let project_file = dir.join("project.json");
    let project_before = fs::read(&project_file).expect("read project");
    let backups_before = backup_ids(&dir);
    fs::create_dir(dir.join("project.json.tmp")).expect("block the temp file");

    assert!(store.save(&named("two")).is_err());

    assert_eq!(
        fs::read(&project_file).expect("reread project"),
        project_before
    );
    assert_eq!(backup_ids(&dir), backups_before);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_fails_before_replacing_the_project_when_an_old_backup_cannot_be_removed() {
    let dir = scratch("failed-prune");
    let mut store = ProjectStore::create(&dir, &named("one")).expect("create");
    store.backup_interval = Duration::ZERO;
    let project_file = dir.join("project.json");
    let project_before = fs::read(&project_file).expect("read project");
    let backups = dir.join("backups");
    fs::remove_dir_all(&backups).expect("clear the first backup");
    fs::create_dir_all(&backups).expect("recreate backups folder");
    fs::create_dir(backups.join("0000000001.json")).expect("oldest backup cannot be removed");
    for sequence in 2..=20 {
        fs::write(backups.join(format!("{sequence:010}.json")), b"old").expect("write backup");
    }

    assert!(store.save(&named("two")).is_err());

    assert_eq!(
        fs::read(&project_file).expect("reread project"),
        project_before
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn restore_refuses_to_replace_a_newer_format_project() {
    let dir = scratch("newer");
    ProjectStore::create(&dir, &named("current")).expect("create");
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
    .expect("write newer project");
    let project_before = fs::read(&project_file).expect("read newer project");
    let backups_before = backup_ids(&dir);

    assert!(matches!(restore_backup(&dir, 1), Err(StoreError::ReadOnly)));

    assert_eq!(
        fs::read(&project_file).expect("reread project"),
        project_before
    );
    assert_eq!(backup_ids(&dir), backups_before);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn restore_refuses_to_replace_an_older_format_project() {
    let dir = scratch("older");
    let mut store = ProjectStore::create(&dir, &named("current")).expect("create");
    store.backup_interval = Duration::ZERO;
    store.save(&named("backup")).expect("save backup");

    let mut body = serde_json::to_value(named("older")).expect("project value");
    body["formatVersion"] = json!(FORMAT_VERSION - 1);
    let envelope = json!({
        "crc": crc32fast::hash(&serde_json::to_vec(&body).expect("project bytes")),
        "formatVersion": FORMAT_VERSION,
        "project": body,
    });
    let project_file = dir.join("project.json");
    fs::write(
        &project_file,
        serde_json::to_vec(&envelope).expect("envelope"),
    )
    .expect("write older project");
    let project_before = fs::read(&project_file).expect("read older project");
    let backups_before = backup_ids(&dir);

    assert!(matches!(
        restore_backup(&dir, backups_before[0]),
        Err(StoreError::UnsupportedVersion { .. })
    ));

    assert_eq!(
        fs::read(&project_file).expect("reread older project"),
        project_before
    );
    assert_eq!(backup_ids(&dir), backups_before);
    let _ = fs::remove_dir_all(&dir);
}
