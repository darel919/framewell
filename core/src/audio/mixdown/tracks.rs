use crate::model::{Project, Track, TrackKind};
use crate::reference::timeline::selection::{TrackList, media_of, plays_sound, track_list};
use crate::render::output::active_sequence;
use crate::retime::is_keyed;

pub(super) fn audio_tracks(project: &Project) -> Result<impl Iterator<Item = &Track>, String> {
    let sequence = active_sequence(project)?;
    let mut indices = track_list(project, TrackList::AudibleAudio);
    if !sequence
        .tracks
        .iter()
        .any(|t| t.kind == TrackKind::Audio && t.solo)
    {
        indices.extend(track_list(project, TrackList::SoundingVideo));
    }
    Ok(indices.into_iter().map(move |i| &sequence.tracks[i]))
}

pub fn engine_mixes_all(project: &Project) -> bool {
    audio_tracks(project).is_ok_and(|mut tracks| tracks.all(|track| engine_mixes(project, track)))
}

fn engine_mixes(project: &Project, track: &Track) -> bool {
    track.ducking.is_none()
        && track.clips.iter().all(|clip| {
            !plays_sound(clip, media_of(project, clip)) || (!is_keyed(clip) && clip.speed == 1.0)
        })
}
