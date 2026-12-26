use framewell_core::edit::{History, Scope};
use framewell_core::model::{FIRST_SEQUENCE_ID, Marker, Project, Sequence};

fn sized_project(name_bytes: usize) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            markers: vec![Marker {
                id: "m1".into(),
                name: "x".repeat(name_bytes),
                ..Marker::default()
            }],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn serialized_len(project: &Project) -> usize {
    serde_json::to_vec(project).expect("serialize").len()
}

#[test]
fn undo_history_keeps_only_the_snapshots_that_fit_the_byte_budget() {
    let snapshot = sized_project(10_000);
    let size = serialized_len(&snapshot);
    let mut history = History::with_byte_budget(100, size * 3 + size / 2);
    for _ in 0..10 {
        history.record(Scope::Project, snapshot.clone());
    }

    let mut current = snapshot.clone();
    let mut steps = 0;
    while let Some(step) = history
        .prepare_undo(&current, FIRST_SEQUENCE_ID)
        .expect("undo")
    {
        current = history.commit(step);
        steps += 1;
    }
    assert_eq!(steps, 3);
}

fn undo_once(history: &mut History, current: &mut Project) {
    let step = history
        .prepare_undo(current, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
        .expect("an entry to undo");
    *current = history.commit(step);
}

#[test]
fn redo_history_is_bounded_by_the_history_limit() {
    let snapshot = sized_project(10);
    let mut history = History::new(2);
    let mut current = snapshot.clone();
    history.record(Scope::Project, snapshot.clone());
    history.record(Scope::Project, snapshot.clone());
    undo_once(&mut history, &mut current);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), current.clone());
    undo_once(&mut history, &mut current);
    undo_once(&mut history, &mut current);

    let mut redone = 0;
    while let Some(step) = history
        .prepare_redo(&current, FIRST_SEQUENCE_ID)
        .expect("redo prepares")
    {
        current = history.commit(step);
        redone += 1;
    }
    assert_eq!(redone, 2);
}

#[test]
fn snapshot_larger_than_the_byte_budget_is_not_kept() {
    let snapshot = sized_project(10_000);
    let size = serialized_len(&snapshot);
    let mut history = History::with_byte_budget(100, size - 1);
    history.record(Scope::Project, snapshot);
    assert!(!history.can_undo(FIRST_SEQUENCE_ID));
}
