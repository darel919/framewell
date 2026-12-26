use std::fs;
use std::path::PathBuf;

use framewell_core::jni_api::session::Session;
use serde_json::Value;

const STATE: &str = r#"{"type":"state"}"#;

fn add_audio_track(name: &str) -> String {
    format!(
        r#"{{"type":"command","command":{{"scope":"timeline","sequenceId":"sequence-main","op":"addTrack","kind":"audio","name":"{name}"}}}}"#
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "framewell-forced-kill-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn track_names(state: &Value) -> Vec<String> {
    state["project"]["sequences"][0]["tracks"]
        .as_array()
        .expect("sequence has tracks")
        .iter()
        .map(|track| track["name"].as_str().expect("track name").to_owned())
        .collect()
}

#[test]
fn edits_committed_before_a_forced_kill_survive_reopen() {
    let dir = scratch("between-edits");
    let mut session = Session::open(&dir, "Trip").expect("open");
    for name in ["A2", "A3", "A4"] {
        session.dispatch(&add_audio_track(name)).expect("edit");
    }
    let before_kill = session.dispatch(STATE).expect("state");
    drop(session);

    let mut reopened = Session::open(&dir, "Trip").expect("reopen after kill");
    let after_reopen = reopened.dispatch(STATE).expect("state after reopen");

    assert_eq!(after_reopen["project"], before_kill["project"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn kill_during_a_save_loses_only_the_unacknowledged_edit() {
    let dir = scratch("mid-save");
    let mut session = Session::open(&dir, "Trip").expect("open");
    session
        .dispatch(&add_audio_track("A2"))
        .expect("first edit");
    session
        .dispatch(&add_audio_track("A3"))
        .expect("second edit");
    let committed = session.dispatch(STATE).expect("state");
    let on_disk = fs::read(dir.join("project.json")).expect("read project");
    fs::write(dir.join("project.json.tmp"), &on_disk[..on_disk.len() / 2])
        .expect("torn temp file from the killed save");
    drop(session);

    let mut reopened = Session::open(&dir, "Trip").expect("reopen after kill");
    let recovered = reopened.dispatch(STATE).expect("state after reopen");
    assert_eq!(track_names(&recovered), track_names(&committed));
    assert_eq!(recovered["project"], committed["project"]);

    let next = reopened
        .dispatch(&add_audio_track("A4"))
        .expect("edit after recovery");
    assert_eq!(track_names(&next).last().map(String::as_str), Some("A4"));
    let _ = fs::remove_dir_all(&dir);
}
