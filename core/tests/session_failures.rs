use std::fs;
use std::path::PathBuf;

use framewell_core::jni_api::session::Session;
use serde_json::json;

const STATE: &str = r#"{"type":"state"}"#;
const UNDO: &str = r#"{"type":"undo","sequenceId":"sequence-main"}"#;
const ADD_AUDIO_TRACK: &str = r#"{"type":"command","command":{"scope":"timeline","sequenceId":"sequence-main","op":"addTrack","kind":"audio","name":"A2"}}"#;
const BATCH_WITH_MISSING_CLIP: &str = r#"{"type":"command","command":{"scope":"timeline","sequenceId":"sequence-main","op":"batch","commands":[{"op":"addTrack","kind":"audio","name":"A2"},{"op":"removeClip","clipId":"missing","ripple":false}]}}"#;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("framewell-session-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn failed_save_leaves_memory_and_disk_unchanged() {
    let dir = scratch("failed-save");
    let mut session = Session::open(&dir, "Trip").expect("open");
    session.dispatch(ADD_AUDIO_TRACK).expect("first edit");
    let project_file = dir.join("project.json");
    let disk_before = fs::read(&project_file).expect("read project");
    let memory_before = session.dispatch(STATE).expect("state");
    fs::create_dir(dir.join("project.json.tmp")).expect("block the temp file");

    assert!(session.dispatch(ADD_AUDIO_TRACK).is_err());

    assert_eq!(session.dispatch(STATE).expect("state"), memory_before);
    assert_eq!(
        fs::read(&project_file).expect("reread project"),
        disk_before
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn failed_batch_applies_none_of_its_commands() {
    let dir = scratch("failed-batch");
    let mut session = Session::open(&dir, "Trip").expect("open");
    let project_file = dir.join("project.json");
    let disk_before = fs::read(&project_file).expect("read project");
    let memory_before = session.dispatch(STATE).expect("state");

    assert!(session.dispatch(BATCH_WITH_MISSING_CLIP).is_err());

    assert_eq!(session.dispatch(STATE).expect("state"), memory_before);
    assert_eq!(
        fs::read(&project_file).expect("reread project"),
        disk_before
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn failed_undo_keeps_the_step_for_a_retry() {
    let dir = scratch("failed-undo");
    let mut session = Session::open(&dir, "Trip").expect("open");
    session.dispatch(ADD_AUDIO_TRACK).expect("edit");
    let edited = session.dispatch(STATE).expect("state");
    fs::create_dir(dir.join("project.json.tmp")).expect("block the temp file");

    assert!(session.dispatch(UNDO).is_err());
    assert_eq!(session.dispatch(STATE).expect("state"), edited);

    fs::remove_dir(dir.join("project.json.tmp")).expect("unblock the temp file");
    let undone = session.dispatch(UNDO).expect("undo retried");
    assert_eq!(undone["canUndo"], json!(false));
    assert_eq!(undone["canRedo"], json!(true));
    let _ = fs::remove_dir_all(&dir);
}
