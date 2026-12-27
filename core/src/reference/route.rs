use crate::model::{Clip, ClipKind, Project, Track, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::output::active_sequence;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub start_us: Us,
    pub end_us: Us,
}

pub fn spans(project: &Project) -> Result<Vec<Span>, String> {
    let sequence = active_sequence(project)?;
    let layers: Vec<&Track> = track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .collect();
    let mut cuts: Vec<Us> = layers
        .iter()
        .flat_map(|track| track.clips.iter())
        .flat_map(|clip| [clip.start_us, clip.end_us()])
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut spans: Vec<Span> = Vec::new();
    for pair in cuts.windows(2) {
        let (from_us, to_us) = (pair[0], pair[1]);
        if !generator_on_top(&layers, from_us) {
            continue;
        }
        match spans.last_mut() {
            Some(last) if last.end_us == from_us => last.end_us = to_us,
            _ => spans.push(Span {
                start_us: from_us,
                end_us: to_us,
            }),
        }
    }
    Ok(spans)
}

fn generator_on_top(layers: &[&Track], at_us: Us) -> bool {
    layers
        .iter()
        .rev()
        .find_map(|track| {
            track
                .clips
                .iter()
                .find(|clip| clip.start_us <= at_us && at_us < clip.end_us())
        })
        .is_some_and(|clip| clip.kind == ClipKind::Generator)
}

pub fn bypassed(project: &Project) -> Project {
    let mut copy = project.clone();
    for clip in copy
        .sequences
        .iter_mut()
        .flat_map(|sequence| sequence.tracks.iter_mut())
        .flat_map(|track| track.clips.iter_mut())
        .filter(|clip| clip.kind == ClipKind::Generator)
    {
        bypass_creative(clip);
    }
    copy
}

fn bypass_creative(clip: &mut Clip) {
    let neutral = Clip::default();
    clip.transform = neutral.transform;
    clip.color = neutral.color;
    clip.lut_path = neutral.lut_path;
    clip.lut_intensity = neutral.lut_intensity;
    clip.lut_kind = neutral.lut_kind;
    clip.lut_colour_space = neutral.lut_colour_space;
    clip.blend_mode = neutral.blend_mode;
    clip.film_grain = None;
    clip.chroma_key = None;
    clip.background_matte = None;
    clip.mask = None;
    clip.stabilisation = None;
    clip.keyframes.clear();
}
