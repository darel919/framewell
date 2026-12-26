use std::fs;
use std::path::PathBuf;

use framewell_core::model::{Clip, FORMAT_VERSION, Project, Track, Transition, TransitionKind};
use framewell_core::store::{ProjectStore, StoreError};
use serde_json::{Value, json};

const V2: &str = include_str!("fixtures/project_v2.json");

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "framewell-transition-{}-{name}",
        std::process::id()
    ))
}

fn stage(name: &str, body: &Value, format_version: u32) -> PathBuf {
    let dir = scratch(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create store dir");
    let crc = crc32fast::hash(&serde_json::to_vec(body).expect("body bytes"));
    let envelope = json!({ "crc": crc, "formatVersion": format_version, "project": body });
    fs::write(
        dir.join("project.json"),
        serde_json::to_vec(&envelope).expect("envelope bytes"),
    )
    .expect("write project");
    dir
}

fn find_clip<'a>(project: &'a Project, id: &str) -> &'a Clip {
    project
        .all_tracks()
        .flat_map(|track| &track.clips)
        .find(|clip| clip.id == id)
        .unwrap_or_else(|| panic!("missing clip {id}"))
}

fn fade(duration_us: i64, outgoing: bool) -> Transition {
    Transition {
        kind: TransitionKind::FadeFromBlack,
        duration_us,
        outgoing,
        ..Transition::default()
    }
}

#[test]
fn legacy_fades_and_transition_in_read_as_unified_transitions() {
    let legacy: Value = serde_json::from_str(V2).expect("fixture is JSON");
    let dir = stage("legacy", &legacy, 2);

    let (_, project, report) = ProjectStore::open(&dir).expect("legacy project opens");

    assert!(!report.read_only);
    let interview = find_clip(&project, "clip-interview");
    assert_eq!(
        interview.unified_transitions(),
        vec![
            Transition {
                kind: TransitionKind::CrossDissolve,
                duration_us: 500_000,
                ..Transition::default()
            },
            fade(250_000, true),
        ]
    );
    assert_eq!(
        find_clip(&project, "clip-music").unified_transitions(),
        vec![fade(500_000, false), fade(500_000, true)]
    );
    let encoded = serde_json::to_value(interview).expect("clip encodes");
    assert_eq!(encoded["fadeOutUs"], json!(250_000));
    assert_eq!(
        encoded["transitionIn"],
        json!({ "kind": "crossDissolve", "durationUs": 500_000 })
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_newer_format_project_opens_read_only_and_is_never_written() {
    let mut source = Project::default();
    source.sequences[0].tracks.push(Track {
        id: "track-v1".into(),
        clips: vec![Clip {
            id: "clip-fade".into(),
            fade_in_us: 500_000,
            transition_in: Some(Transition {
                kind: TransitionKind::Wipe,
                duration_us: 750_000,
                ..Transition::default()
            }),
            ..Clip::default()
        }],
        ..Track::default()
    });
    let body = serde_json::to_value(&source).expect("project encodes");
    let dir = stage("newer", &body, FORMAT_VERSION + 1);
    let before = fs::read(dir.join("project.json")).expect("read newer project");

    let (mut store, project, report) = ProjectStore::open(&dir).expect("newer project opens");

    assert!(report.read_only);
    assert_eq!(
        find_clip(&project, "clip-fade").unified_transitions(),
        vec![
            fade(500_000, false),
            Transition {
                kind: TransitionKind::Wipe,
                duration_us: 750_000,
                ..Transition::default()
            },
        ]
    );
    assert!(matches!(store.save(&project), Err(StoreError::ReadOnly)));
    assert_eq!(
        fs::read(dir.join("project.json")).expect("read project"),
        before
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn transition_out_reads_as_an_outgoing_transition_and_stays_off_older_clips() {
    let wipe = Transition {
        kind: TransitionKind::Wipe,
        duration_us: 750_000,
        ..Transition::default()
    };
    let clip = Clip {
        transition_out: Some(wipe.clone()),
        ..Clip::default()
    };

    assert_eq!(
        clip.unified_transitions(),
        vec![Transition {
            outgoing: true,
            ..wipe
        }]
    );
    let untouched = serde_json::to_value(Clip::default()).expect("clip encodes");
    assert!(untouched.get("transitionOut").is_none());
}
