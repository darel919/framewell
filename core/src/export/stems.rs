use crate::model::Project;
use crate::reference::timeline::selection::{TrackList, track_list};
use serde::{Deserialize, Serialize};

const MISSING_SEQUENCE: &str = "The exported sequence no longer exists.";
const NOT_A_STEM: &str = "The requested track is not an audio stem of this sequence.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stem {
    pub track_id: String,
    pub track_name: String,
}

pub fn stems(project: &Project, sequence_id: &str) -> Result<Vec<Stem>, String> {
    let scoped = scoped(project, sequence_id);
    let sequence = scoped.sequence(sequence_id).ok_or(MISSING_SEQUENCE)?;
    Ok(mixed_indices(&scoped)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index).map(|track| (index, track)))
        .map(|(index, track)| Stem {
            track_id: track.id.clone(),
            track_name: track_name(&track.name, index),
        })
        .collect())
}

pub fn view(project: &Project, sequence_id: &str, track_id: &str) -> Result<Project, String> {
    let listed = stems(project, sequence_id)?;
    if !listed.iter().any(|stem| stem.track_id == track_id) {
        return Err(NOT_A_STEM.to_owned());
    }
    let mut view = scoped(project, sequence_id);
    let sequence = view
        .sequences
        .iter_mut()
        .find(|sequence| sequence.id == sequence_id)
        .ok_or(MISSING_SEQUENCE)?;
    for track in &mut sequence.tracks {
        track.mute |= track.id != track_id;
    }
    Ok(view)
}

fn scoped(project: &Project, sequence_id: &str) -> Project {
    let mut scoped = project.clone();
    scoped.active_sequence_id = sequence_id.to_owned();
    scoped
}

fn mixed_indices(project: &Project) -> Vec<usize> {
    let mut indices = track_list(project, TrackList::AudibleAudio);
    indices.extend(track_list(project, TrackList::SoundingVideo));
    indices.sort_unstable();
    indices.dedup();
    indices
}

fn track_name(name: &str, index: usize) -> String {
    if name.trim().is_empty() {
        format!("Track {}", index + 1)
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::naming;
    use crate::model::{Clip, Media, MediaKind, Track, TrackKind};

    fn clipped(id: &str, name: &str, kind: TrackKind) -> Track {
        Track {
            id: id.into(),
            name: name.into(),
            kind,
            clips: vec![Clip {
                id: format!("{id}-clip"),
                media_id: Some("m".into()),
                duration_us: 500_000,
                ..Clip::default()
            }],
            ..Track::default()
        }
    }

    fn project() -> Project {
        let mut project = Project::default();
        project.media.push(Media {
            id: "m".into(),
            uri: "sound.wav".into(),
            kind: MediaKind::Audio,
            has_audio: true,
            ..Media::default()
        });
        let muted = Track {
            mute: true,
            ..clipped("a2", "Muted", TrackKind::Audio)
        };
        let empty = Track {
            id: "a3".into(),
            kind: TrackKind::Audio,
            ..Track::default()
        };
        project.sequences[0].tracks = vec![
            clipped("a1", "Dialogue", TrackKind::Audio),
            muted,
            empty,
            clipped("a4", "", TrackKind::Audio),
            clipped("v1", "Camera", TrackKind::Video),
        ];
        project
    }

    fn sequence_id(project: &Project) -> String {
        project.active_sequence_id.clone()
    }

    fn ids(stems: &[Stem]) -> Vec<&str> {
        stems.iter().map(|stem| stem.track_id.as_str()).collect()
    }

    #[test]
    fn stems_are_the_tracks_of_the_mix_and_unnamed_ones_get_a_number() {
        let project = project();
        let listed = stems(&project, &sequence_id(&project)).expect("the sequence exists");
        assert_eq!(ids(&listed), ["a1", "a4", "v1"]);
        assert_eq!(listed[1].track_name, "Track 4");
    }

    #[test]
    fn a_solo_track_is_the_only_stem_as_in_the_full_mix() {
        let mut project = project();
        project.sequences[0].tracks[3].solo = true;
        let listed = stems(&project, &sequence_id(&project)).expect("the sequence exists");
        assert_eq!(ids(&listed), ["a4"]);
    }

    #[test]
    fn a_stem_view_plays_only_its_own_track() {
        let project = project();
        let id = sequence_id(&project);
        let view = view(&project, &id, "a4").expect("a4 is a stem");
        assert_eq!(
            ids(&stems(&view, &id).expect("the view has a sequence")),
            ["a4"]
        );
        assert!(view.sequences[0].tracks[0].mute);
        assert!(!view.sequences[0].tracks[3].mute);
    }

    #[test]
    fn a_track_that_is_not_in_the_mix_has_no_stem_view() {
        let project = project();
        let id = sequence_id(&project);
        assert_eq!(view(&project, &id, "a2").err().as_deref(), Some(NOT_A_STEM));
    }

    #[test]
    fn stem_names_are_safe_and_stay_unique() {
        assert_eq!(
            naming::stem_file_name("Trip: day/1", "Dia*logue"),
            "Trip_ day_1 - Dia_logue.m4a"
        );
        let taken = vec!["Mix.m4a".to_owned()];
        assert_eq!(naming::unique_name(&taken, "mix.m4a"), "mix (2).m4a");
        assert_eq!(naming::unique_name(&taken, "Other.m4a"), "Other.m4a");
    }
}
