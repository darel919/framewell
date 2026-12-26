use framewell_core::edit::{Command, EditError, TimelineEdit, apply};
use framewell_core::model::{FIRST_SEQUENCE_ID, Marker, Project, Sequence};
use framewell_core::store::ProjectStore;
use std::fs;

fn marker(id: &str, color_argb: u32) -> Marker {
    Marker {
        id: id.into(),
        time_us: 1_000_000,
        name: "Cut".into(),
        color_argb,
    }
}

#[test]
fn recoloring_a_marker_keeps_its_slot_and_other_fields() {
    let mut project = Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            markers: vec![marker("m1", 0xFF3B82F6), marker("m2", 0xFF22C55E)],
            ..Sequence::default()
        }],
        ..Project::default()
    };
    let dir = std::env::temp_dir().join(format!("framewell-markers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut store = ProjectStore::create(&dir, &project).expect("create");

    apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::UpdateMarker {
                marker: marker("m1", 0xFFEF4444),
            },
        ),
    )
    .unwrap();
    store.save(&project).expect("save");
    let (_, reopened, _) = ProjectStore::open(&dir).expect("reopen");
    let _ = fs::remove_dir_all(&dir);

    let expected = vec![marker("m1", 0xFFEF4444), marker("m2", 0xFF22C55E)];
    assert_eq!(project.sequences[0].markers, expected);
    assert_eq!(reopened.sequences[0].markers, expected);
}

#[test]
fn recoloring_an_unknown_marker_is_rejected_and_leaves_markers_unchanged() {
    let mut project = Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            markers: vec![marker("m1", 0xFF3B82F6)],
            ..Sequence::default()
        }],
        ..Project::default()
    };

    assert_eq!(
        apply(
            &mut project,
            Command::timeline(
                FIRST_SEQUENCE_ID,
                TimelineEdit::UpdateMarker {
                    marker: marker("missing", 0xFFEF4444),
                }
            ),
        ),
        Err(EditError::NotFound {
            entity: "marker",
            id: "missing".into()
        })
    );
    assert_eq!(project.sequences[0].markers, vec![marker("m1", 0xFF3B82F6)]);
}
