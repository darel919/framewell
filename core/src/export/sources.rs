use crate::export::range::ExportRange;
use crate::model::{Clip, ClipKind, Media, Project, Track, TrackKind};
use crate::reference::timeline::selection::{
    TrackList, media_of, plays_sound, track_list, track_states,
};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub name: String,
    pub uri: String,
}

pub fn needed_media_ids(project: &Project) -> Vec<String> {
    let mut ids = Vec::new();
    for clip in active_tracks(project)
        .iter()
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled && clip.kind == ClipKind::Media)
    {
        if let Some(id) = clip.media_id.as_deref()
            && !ids.iter().any(|known| known == id)
        {
            ids.push(id.to_owned());
        }
    }
    ids
}

fn needed_ids(project: &Project, range: Option<ExportRange>, audio_only: bool) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for clip in
        selected_clips(project, range, audio_only).filter(|clip| clip.kind == ClipKind::Media)
    {
        if let Some(id) = clip.media_id.as_deref()
            && !ids.iter().any(|known| known == id)
        {
            ids.push(id.to_owned());
        }
    }
    ids
}

pub fn needed(project: &Project, range: Option<ExportRange>, audio_only: bool) -> Vec<Source> {
    needed_ids(project, range, audio_only)
        .iter()
        .map(|id| source_of(project, id))
        .collect()
}

pub fn missing(
    project: &Project,
    readable: &[String],
    range: Option<ExportRange>,
    audio_only: bool,
) -> Vec<Source> {
    needed_ids(project, range, audio_only)
        .iter()
        .filter_map(|id| missing_source(project, id, readable))
        .collect()
}

fn missing_source(project: &Project, id: &str, readable: &[String]) -> Option<Source> {
    let Some(media) = find_media(project, id) else {
        return Some(unknown_source(id));
    };
    let available = !media.offline && readable.contains(&media.uri);
    (!available).then(|| source_of_media(media))
}

fn source_of(project: &Project, id: &str) -> Source {
    find_media(project, id).map_or_else(|| unknown_source(id), source_of_media)
}

fn unknown_source(id: &str) -> Source {
    Source {
        name: id.to_owned(),
        uri: id.to_owned(),
    }
}

fn source_of_media(media: &Media) -> Source {
    let name = if media.name.trim().is_empty() {
        &media.uri
    } else {
        &media.name
    };
    Source {
        name: name.clone(),
        uri: media.uri.clone(),
    }
}

fn find_media<'a>(project: &'a Project, id: &str) -> Option<&'a Media> {
    project.media.iter().find(|media| media.id == id)
}

fn selected_clips(
    project: &Project,
    range: Option<ExportRange>,
    audio_only: bool,
) -> impl Iterator<Item = &Clip> {
    let tracks = active_tracks(project);
    let video = track_list(project, TrackList::VisibleVideo);
    let states = track_states(project);
    tracks.iter().enumerate().flat_map(move |(index, track)| {
        let picture = !audio_only && video.contains(&index);
        let audible = states
            .get(index)
            .is_some_and(|state| !state.is_inactive && !state.is_silenced);
        track.clips.iter().filter(move |clip| {
            let within = range.is_none_or(|span| {
                clip.start_us < span.end_us
                    && clip.start_us.saturating_add(clip.duration_us) > span.start_us
            });
            let media = media_of(project, clip);
            let sound = audible
                && matches!(track.kind, TrackKind::Audio | TrackKind::Video)
                && (plays_sound(clip, media)
                    || (media.is_none() && !clip.detached_audio && !clip.reversed));
            clip.enabled && within && (picture || sound)
        })
    })
}

fn active_tracks(project: &Project) -> &[Track] {
    match project.sequence(&project.active_sequence_id) {
        Some(sequence) => &sequence.tracks,
        None => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::{missing, needed};
    use crate::export::range::ExportRange;
    use crate::model::{Clip, Media, MediaKind, Project, Track, TrackKind};

    #[test]
    fn preflight_checks_only_contributors_in_the_requested_window() {
        let clip = |id: &str, start_us| Clip {
            media_id: Some(id.into()),
            start_us,
            duration_us: 100,
            ..Clip::default()
        };
        let mut project = Project {
            media: ["picture", "later", "muted", "sound"]
                .into_iter()
                .map(|id| Media {
                    id: id.into(),
                    uri: id.into(),
                    kind: if id == "sound" {
                        MediaKind::Audio
                    } else {
                        MediaKind::Video
                    },
                    offline: true,
                    ..Media::default()
                })
                .collect(),
            ..Project::default()
        };
        project.sequences[0].tracks = vec![
            Track {
                clips: vec![clip("picture", 0), clip("later", 100)],
                ..Track::default()
            },
            Track {
                mute: true,
                clips: vec![clip("muted", 0)],
                ..Track::default()
            },
            Track {
                kind: TrackKind::Audio,
                clips: vec![clip("sound", 0)],
                ..Track::default()
            },
        ];
        let range = Some(ExportRange {
            start_us: 0,
            end_us: 100,
        });
        let video = needed(&project, range, false);
        assert_eq!(
            video
                .iter()
                .map(|source| source.uri.as_str())
                .collect::<Vec<_>>(),
            vec!["picture", "sound"]
        );
        let audio = missing(&project, &[], range, true);
        assert_eq!(
            audio
                .iter()
                .map(|source| source.uri.as_str())
                .collect::<Vec<_>>(),
            vec!["sound"]
        );
    }
}
