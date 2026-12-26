use framewell_core::edit::{Command, TimelineEdit, apply};
use framewell_core::model::{FIRST_SEQUENCE_ID, Marker, Project, Sequence};
use framewell_core::store::ProjectStore;
use std::fs;

fn marker(id: &str, time_us: i64, name: &str) -> Marker {
    Marker {
        id: id.into(),
        time_us,
        name: name.into(),
        color_argb: 0xFF3B82F6,
    }
}

fn timeline(edit: TimelineEdit) -> Command {
    Command::timeline(FIRST_SEQUENCE_ID, edit)
}

#[test]
fn marker_adds_edits_and_deletes_survive_save_and_reopen() {
    let dir = std::env::temp_dir().join(format!("framewell-edit-markers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut project = Project {
        active_sequence_id: FIRST_SEQUENCE_ID.into(),
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            ..Sequence::default()
        }],
        ..Project::default()
    };
    let mut store = ProjectStore::create(&dir, &project).unwrap();

    let edits = [
        TimelineEdit::AddMarkers {
            markers: vec![marker("m1", 1_000, "Intro"), marker("m2", 2_000, "Cut")],
        },
        TimelineEdit::UpdateMarker {
            marker: marker("m1", 1_500, "Renamed"),
        },
        TimelineEdit::RemoveMarker {
            marker_id: "m2".into(),
        },
        TimelineEdit::AddMarker {
            marker: marker("m3", 3_000, "Outro"),
        },
    ];
    for edit in edits {
        apply(&mut project, timeline(edit)).unwrap();
    }
    store.save(&project).unwrap();

    let (_, reopened, _) = ProjectStore::open(&dir).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        reopened.sequences[0].markers,
        vec![marker("m1", 1_500, "Renamed"), marker("m3", 3_000, "Outro")]
    );
}
