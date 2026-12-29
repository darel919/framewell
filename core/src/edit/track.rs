use super::EditError;
use super::rules::{ensure_unlocked, position_of, resolve_id, validate_clip};
use crate::model::{Project, Sequence, Track, TrackKind};

pub fn add(
    project: &mut Project,
    sequence: &mut Sequence,
    id: String,
    kind: TrackKind,
    name: String,
) -> Result<(), EditError> {
    let id = resolve_id(project, id, "track", |_, candidate| {
        sequence.tracks.iter().any(|t| t.id == candidate)
    })?;
    sequence.tracks.push(Track {
        id,
        name,
        kind,
        ..Track::default()
    });
    Ok(())
}

pub fn update(
    project: &Project,
    sequence: &mut Sequence,
    mut track: Track,
) -> Result<(), EditError> {
    let slot = position_of(&sequence.tracks, "track", &track.id, |t| t.id.as_str())?;
    track.clips = std::mem::take(&mut sequence.tracks[slot].clips);
    for clip in &track.clips {
        validate_clip(&project.media, &track, clip)?;
    }
    ensure_ducking_source(sequence, &track)?;
    sequence.tracks[slot] = track;
    Ok(())
}

fn ensure_ducking_source(sequence: &Sequence, track: &Track) -> Result<(), EditError> {
    let Some(ducking) = track.ducking.as_ref() else {
        return Ok(());
    };
    if ducking.source_track_id == track.id {
        return Err(EditError::Invalid("a track cannot duck itself"));
    }
    position_of(&sequence.tracks, "track", &ducking.source_track_id, |t| {
        t.id.as_str()
    })
    .map(|_| ())
}

pub fn remove(sequence: &mut Sequence, track_id: &str) -> Result<(), EditError> {
    let slot = position_of(&sequence.tracks, "track", track_id, |t| t.id.as_str())?;
    ensure_unlocked(&sequence.tracks[slot])?;
    sequence.tracks.remove(slot);
    for track in &mut sequence.tracks {
        if track
            .ducking
            .as_ref()
            .is_some_and(|d| d.source_track_id == track_id)
        {
            track.ducking = None;
        }
    }
    Ok(())
}
