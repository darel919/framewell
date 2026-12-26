use framewell_core::edit::{Command, TimelineEdit, apply};
use framewell_core::model::{FIRST_SEQUENCE_ID, PreMapping, Project};
use framewell_core::store::ProjectStore;
use serde_json::json;
use std::fs;

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": FIRST_SEQUENCE_ID,
        "media": [{
            "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
            "width": 64, "height": 64,
            "colour": {"standard": "BT2020", "transfer": "PQ"},
        }],
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": 64, "height": 64,
            "tracks": [{"id": "v", "kind": "video", "clips": [{
                "id": "c", "mediaId": "m", "startUs": 0, "durationUs": 1_000_000,
            }]}],
        }],
    }))
    .expect("test project")
}

fn clip_pre_mapping(project: &Project) -> PreMapping {
    project.sequences[0].tracks[0].clips[0].pre_mapping
}

fn set_pre_mapping(project: &mut Project, mapping: PreMapping) {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetPreMapping {
                clip_id: "c".into(),
                mapping,
            },
        ),
    )
    .expect("pre-mapping edit");
}

#[test]
fn highlight_recovery_survives_save_and_reopen_and_reset_returns_the_default() {
    let dir =
        std::env::temp_dir().join(format!("framewell-highlight-reopen-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut edited = project();
    let mut store = ProjectStore::create(&dir, &edited).expect("create project");
    let recovered = PreMapping {
        exposure_stops: 0.0,
        highlight_recovery: 0.8,
    };
    set_pre_mapping(&mut edited, recovered);
    store.save(&edited).expect("save recovery");
    let (mut store, mut reopened, _) = ProjectStore::open(&dir).expect("reopen recovery");
    assert_eq!(clip_pre_mapping(&reopened), recovered);
    set_pre_mapping(&mut reopened, PreMapping::default());
    store.save(&reopened).expect("save reset");
    let (_, after_reset, _) = ProjectStore::open(&dir).expect("reopen reset");
    assert_eq!(clip_pre_mapping(&after_reset), PreMapping::default());
    let _ = fs::remove_dir_all(&dir);
}
