use framewell_core::edit::{Command, EditError, apply};
use framewell_core::model::{Marker, Project};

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
        markers: vec![marker("m1", 0xFF3B82F6), marker("m2", 0xFF22C55E)],
        ..Project::default()
    };

    apply(
        &mut project,
        Command::UpdateMarker {
            marker: marker("m1", 0xFFEF4444),
        },
    )
    .unwrap();

    assert_eq!(
        project.markers,
        vec![marker("m1", 0xFFEF4444), marker("m2", 0xFF22C55E)]
    );
}

#[test]
fn recoloring_an_unknown_marker_is_rejected_and_leaves_markers_unchanged() {
    let mut project = Project {
        markers: vec![marker("m1", 0xFF3B82F6)],
        ..Project::default()
    };

    assert_eq!(
        apply(
            &mut project,
            Command::UpdateMarker {
                marker: marker("missing", 0xFFEF4444),
            },
        ),
        Err(EditError::NotFound {
            entity: "marker",
            id: "missing".into()
        })
    );
    assert_eq!(project.markers, vec![marker("m1", 0xFF3B82F6)]);
}
