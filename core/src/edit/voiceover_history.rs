use crate::model::{Project, Sequence};
use std::collections::HashSet;

fn take_ids(sequence: &Sequence) -> impl Iterator<Item = &str> {
    sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.voiceover.as_ref())
        .flat_map(|group| &group.takes)
        .map(|take| take.media_id.as_str())
}

pub(super) fn uses_media(sequence: &Sequence, id: &str) -> bool {
    take_ids(sequence).any(|take| take == id)
        || sequence
            .tracks
            .iter()
            .flat_map(|track| &track.clips)
            .any(|clip| clip.media_id.as_deref() == Some(id))
}

pub(super) fn restore_take_media(
    project: &mut Project,
    snapshot: &Project,
    source: &Sequence,
    departed: &HashSet<String>,
) {
    let restored: HashSet<_> = take_ids(source).collect();
    for media in &snapshot.media {
        if restored.contains(media.id.as_str())
            && !project.media.iter().any(|current| current.id == media.id)
        {
            project.media.push(media.clone());
        }
    }
    for id in departed {
        if !snapshot.media.iter().any(|media| media.id == *id)
            && !project
                .sequences
                .iter()
                .any(|sequence| uses_media(sequence, id))
        {
            project.media.retain(|media| media.id != *id);
        }
    }
}

pub(super) fn take_media_ids(sequence: &Sequence) -> HashSet<String> {
    take_ids(sequence).map(str::to_owned).collect()
}

pub(super) fn keep_sequence_recordings(project: &mut Project, snapshot: &Project) {
    let take_ids: HashSet<_> = project
        .sequences
        .iter()
        .filter(|sequence| snapshot.sequence(&sequence.id).is_some())
        .flat_map(take_ids)
        .collect();
    project.media.retain(|media| {
        take_ids.contains(media.id.as_str())
            && !snapshot
                .media
                .iter()
                .any(|previous| previous.id == media.id)
    });
    project.media.extend(snapshot.media.iter().cloned());
}
