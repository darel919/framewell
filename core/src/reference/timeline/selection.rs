use crate::model::{Clip, ClipKind, Media, MediaKind, Project, Track, TrackKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrackList {
    VisibleVideo,
    PictureTracks,
    TextTracks,
    AudibleAudio,
    SoundingVideo,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackState {
    pub track_id: String,
    pub has_sound: bool,
    pub is_inactive: bool,
    pub is_silenced: bool,
}

pub fn track_list(project: &Project, list: TrackList) -> Vec<usize> {
    match list {
        TrackList::VisibleVideo => visible_video(project),
        TrackList::PictureTracks => picture_tracks(project),
        TrackList::TextTracks => text_tracks(project),
        TrackList::AudibleAudio => audible_audio(project),
        TrackList::SoundingVideo => sounding_video(project),
    }
}

pub fn track_states(project: &Project) -> Vec<TrackState> {
    active_tracks(project)
        .iter()
        .map(|track| TrackState {
            track_id: track.id.clone(),
            has_sound: has_sound(project, track),
            is_inactive: is_inactive(project, track),
            is_silenced: is_silenced(project, track),
        })
        .collect()
}

pub fn plays_sound(clip: &Clip, media: Option<&Media>) -> bool {
    clip.enabled
        && !clip.reversed
        && !clip.detached_audio
        && (reference_tone(clip) || carries_sound(media))
}

pub fn reference_tone(clip: &Clip) -> bool {
    clip.kind == ClipKind::Generator
        && clip
            .generator
            .is_some_and(|generator| generator.reference_tone)
}

pub fn media_of<'a>(project: &'a Project, clip: &Clip) -> Option<&'a Media> {
    let media_id = clip.media_id.as_deref()?;
    project.media.iter().find(|media| media.id == media_id)
}

pub fn find_track<'a>(project: &'a Project, track_id: &str) -> Result<&'a Track, String> {
    active_tracks(project)
        .iter()
        .find(|track| track.id == track_id)
        .ok_or_else(|| format!("unknown track {track_id}"))
}

fn active_tracks(project: &Project) -> &[Track] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => &sequence.tracks,
        None => &[],
    }
}

fn visible_video(project: &Project) -> Vec<usize> {
    indexed_tracks(project)
        .filter(|(_, track)| {
            track.kind == TrackKind::Video
                && !track.mute
                && track.clips.iter().any(|clip| clip.enabled)
        })
        .map(|(index, _)| index)
        .collect()
}

fn picture_tracks(project: &Project) -> Vec<usize> {
    let tracks = active_tracks(project);
    let visible = visible_video(project);
    let top = visible.iter().rposition(|&index| {
        tracks[index]
            .clips
            .iter()
            .any(|clip| clip.enabled && carries_picture(clip))
    });
    visible
        .into_iter()
        .take(top.map_or(0, |position| position + 1))
        .collect()
}

fn text_tracks(project: &Project) -> Vec<usize> {
    let picture_count = picture_tracks(project).len();
    visible_video(project)
        .into_iter()
        .skip(picture_count)
        .collect()
}

fn audible_audio(project: &Project) -> Vec<usize> {
    indexed_tracks(project)
        .filter(|(_, track)| {
            track.kind == TrackKind::Audio
                && !is_inactive(project, track)
                && has_sound(project, track)
        })
        .map(|(index, _)| index)
        .collect()
}

fn sounding_video(project: &Project) -> Vec<usize> {
    let tracks = active_tracks(project);
    visible_video(project)
        .into_iter()
        .filter(|&index| {
            has_sound(project, &tracks[index]) && !is_silenced(project, &tracks[index])
        })
        .collect()
}

fn indexed_tracks(project: &Project) -> impl Iterator<Item = (usize, &Track)> {
    active_tracks(project).iter().enumerate()
}

fn carries_picture(clip: &Clip) -> bool {
    matches!(clip.kind, ClipKind::Media | ClipKind::Generator)
}

fn carries_sound(media: Option<&Media>) -> bool {
    media.is_some_and(|media| media.kind == MediaKind::Audio || media.has_audio)
}

fn has_sound(project: &Project, track: &Track) -> bool {
    track
        .clips
        .iter()
        .any(|clip| plays_sound(clip, media_of(project, clip)))
}

fn is_inactive(project: &Project, track: &Track) -> bool {
    match track.kind {
        TrackKind::Video => track.mute,
        TrackKind::Audio => track.mute || is_silenced(project, track),
    }
}

fn is_silenced(project: &Project, track: &Track) -> bool {
    audio_solo_active(project) && !(track.kind == TrackKind::Audio && track.solo)
}

fn audio_solo_active(project: &Project) -> bool {
    active_tracks(project)
        .iter()
        .any(|track| track.kind == TrackKind::Audio && track.solo)
}
