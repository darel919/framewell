use super::EditError;
use super::rules::{ensure_clear, ensure_unlocked, fit_fades, locate_clip, validate_clip};
use crate::model::{Clip, Media, Project, Sequence, Track, Us};
use crate::retime::source_span;

pub fn slide(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    delta_us: Us,
) -> Result<(), EditError> {
    for id in slide_group(sequence, clip_id)? {
        slide_one(project, sequence, &id, delta_us)?;
    }
    Ok(())
}

fn slide_group(sequence: &Sequence, clip_id: &str) -> Result<Vec<String>, EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    let clip = &sequence.tracks[track_index].clips[index];
    let mut group = vec![clip.id.clone()];
    if let Some(link) = clip.link_id.as_deref() {
        group.extend(
            sequence
                .tracks
                .iter()
                .flat_map(|track| &track.clips)
                .filter(|other| other.id != clip.id && other.link_id.as_deref() == Some(link))
                .map(|other| other.id.clone()),
        );
    }
    Ok(group)
}

fn slide_one(
    project: &Project,
    sequence: &mut Sequence,
    clip_id: &str,
    delta_us: Us,
) -> Result<(), EditError> {
    let (track_index, index) = locate_clip(sequence, clip_id)?;
    let media = &project.media;
    let track = &mut sequence.tracks[track_index];
    ensure_unlocked(track)?;
    let left = left_neighbour(track, index);
    let right = right_neighbour(track, index);
    if let Some(left) = left {
        track.clips[left].duration_us += delta_us;
    }
    if let Some(right) = right {
        let next = &mut track.clips[right];
        next.start_us += delta_us;
        next.duration_us -= delta_us;
        let span = source_span(next, delta_us);
        next.source_in_us += span;
    }
    track.clips[index].start_us += delta_us;
    for changed in [Some(index), left, right].into_iter().flatten() {
        fit_fades(&mut track.clips[changed]);
    }
    check_slid(media, track, index, [left, right])?;
    ensure_clear(track, index)?;
    track.clips.sort_by_key(|clip| clip.start_us);
    Ok(())
}

fn left_neighbour(track: &Track, index: usize) -> Option<usize> {
    let left = index.checked_sub(1)?;
    (track.clips[left].end_us() == track.clips[index].start_us).then_some(left)
}

fn right_neighbour(track: &Track, index: usize) -> Option<usize> {
    let right = index + 1;
    track
        .clips
        .get(right)
        .is_some_and(|next| next.start_us == track.clips[index].end_us())
        .then_some(right)
}

fn check_slid(
    media: &[Media],
    track: &Track,
    index: usize,
    neighbours: [Option<usize>; 2],
) -> Result<(), EditError> {
    validate_clip(media, track, &track.clips[index])?;
    for neighbour in neighbours.into_iter().flatten() {
        check_handles(media, track, &track.clips[neighbour])?;
    }
    Ok(())
}

fn check_handles(media: &[Media], track: &Track, clip: &Clip) -> Result<(), EditError> {
    if clip.source_in_us < 0 {
        return Err(insufficient_handles(clip));
    }
    validate_clip(media, track, clip).map_err(|error| match error {
        EditError::SourceOutOfRange { .. } => insufficient_handles(clip),
        other => other,
    })
}

fn insufficient_handles(clip: &Clip) -> EditError {
    EditError::InsufficientHandles {
        clip_id: clip.id.clone(),
    }
}
