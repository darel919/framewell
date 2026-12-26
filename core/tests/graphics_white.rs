use framewell_core::edit::{Command, TimelineEdit, apply};
use framewell_core::model::{FIRST_SEQUENCE_ID, Project};

#[test]
fn an_unsupported_graphics_white_is_rejected_and_leaves_the_project_unchanged() {
    let mut project = Project::default();
    let before = project.clone();
    let command = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetGraphicsWhite { nits: 250 },
    );
    assert!(apply(&mut project, command).is_err());
    assert_eq!(project, before);
}
