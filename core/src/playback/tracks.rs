use crate::model::{Project, Track};

pub fn active_tracks(project: &Project) -> &[Track] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => &sequence.tracks,
        None => &[],
    }
}
