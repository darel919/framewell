use super::input::{InputConfidence, effective_input, recognized_master, signal_for};
use crate::color::master::{DIFFUSE_WHITE_NITS, PEAK_NITS, SDR_WHITE_NITS};
use crate::color::transfer_constants::WORKING_WHITE_NITS;
use crate::model::{
    Clip, ClipKind, ColourIntent, ColourSignal, GRAPHICS_WHITE_PRESETS_NITS, Media, MediaKind,
    Project, Sequence, SequenceColourPolicy, Track, TrackKind,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceColor<'a> {
    pub sequence_id: &'a str,
    pub policy_version: u32,
    pub intent: ColourIntent,
    pub master: Option<ColourIntent>,
    pub output_signal: Option<ColourSignal>,
    pub minimum_output_depth: Option<u8>,
    pub origin_media_id: Option<&'a str>,
    pub pending_media_id: Option<&'a str>,
    pub legacy: bool,
    pub legacy_grade_domain: bool,
    pub working_gamut: &'static str,
    pub working_domain: &'static str,
    pub minimum_working_depth: u8,
    pub working_scale_nits: u32,
    pub reference_white_nits: u32,
    pub graphics_white_nits: u32,
    pub hdr_graphics_white_nits: u32,
    pub graphics_white_presets_nits: [u32; 4],
    pub peak_nits: u32,
    pub sdr_reference_gamma: f32,
    pub reference_black_nits: f32,
    pub hlg_system_gamma: f32,
    pub hlg_reference_display_peak_nits: u32,
    pub hlg_reference_surround_nits: u32,
    pub tone_mapping_id: &'static str,
    pub tone_mapping_revision: u32,
    pub gamut_mapping_id: &'static str,
    pub gamut_mapping_revision: u32,
}

pub fn sequence_color(sequence: &Sequence) -> Result<SequenceColor<'_>, &'static str> {
    let policy = &sequence.colour_policy;
    if !policy.is_supported() {
        return Err("unsupported required sequence colour policy");
    }
    let master = policy.master();
    let hdr = matches!(master, Some(ColourIntent::Pq | ColourIntent::Hlg));
    let peak = if hdr { PEAK_NITS } else { SDR_WHITE_NITS } as u32;
    let white = if hdr {
        DIFFUSE_WHITE_NITS
    } else {
        SDR_WHITE_NITS
    } as u32;
    Ok(SequenceColor {
        sequence_id: &sequence.id,
        policy_version: policy.version,
        intent: policy.intent,
        master,
        output_signal: master.and_then(|intent| signal_for(intent, false)),
        minimum_output_depth: master.map(|_| if hdr { 10 } else { 8 }),
        origin_media_id: policy.origin_media_id.as_deref(),
        pending_media_id: policy.pending_media_id.as_deref(),
        legacy: policy.legacy,
        legacy_grade_domain: policy.legacy_grade_domain,
        working_gamut: "bt2020D65",
        working_domain: "displayLinear",
        minimum_working_depth: 16,
        working_scale_nits: WORKING_WHITE_NITS as u32,
        reference_white_nits: white,
        graphics_white_nits: if hdr {
            policy.graphics_white_nits()
        } else {
            white
        },
        hdr_graphics_white_nits: policy.graphics_white_nits(),
        graphics_white_presets_nits: GRAPHICS_WHITE_PRESETS_NITS,
        peak_nits: peak,
        sdr_reference_gamma: 2.4,
        reference_black_nits: 0.0,
        hlg_system_gamma: 1.2,
        hlg_reference_display_peak_nits: PEAK_NITS as u32,
        hlg_reference_surround_nits: 5,
        tone_mapping_id: "framewellExponentialShoulder",
        tone_mapping_revision: 2,
        gamut_mapping_id: "framewellLuminancePivot",
        gamut_mapping_revision: 1,
    })
}

fn consider_original(policy: &mut SequenceColourPolicy, clip: &Clip, media: &Media) {
    let is_pending = policy.pending_media_id.as_deref() == Some(media.id.as_str());
    if policy.legacy
        || policy.intent != ColourIntent::Automatic
        || policy.automatic_master.is_some()
        || (policy.pending_media_id.is_some() && !is_pending)
        || clip.kind != ClipKind::Media
        || media.kind != MediaKind::Video
    {
        return;
    }
    let input = effective_input(media, clip);
    if !media.offline
        && input.confidence != InputConfidence::Unresolved
        && let Some(master) = recognized_master(input.signal)
    {
        policy.automatic_master = Some(master);
        policy.origin_media_id = Some(media.id.clone());
        policy.pending_media_id = None;
    } else {
        policy.pending_media_id = Some(media.id.clone());
    }
}

fn video_media_clips(tracks: &[Track]) -> Vec<&Clip> {
    let mut clips: Vec<&Clip> = tracks
        .iter()
        .filter(|track| track.kind == TrackKind::Video)
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.kind == ClipKind::Media)
        .collect();
    clips.sort_by_key(|clip| clip.start_us);
    clips
}

pub(crate) fn consider_timeline(project: &Project, sequence: &mut Sequence) {
    consider_timeline_media(&project.media, sequence);
}

pub(crate) fn consider_timeline_media(media: &[Media], sequence: &mut Sequence) {
    let Sequence {
        tracks,
        colour_policy,
        ..
    } = sequence;
    for clip in video_media_clips(tracks) {
        let original = media
            .iter()
            .find(|media| Some(media.id.as_str()) == clip.media_id.as_deref());
        if let Some(media) = original {
            consider_original(colour_policy, clip, media);
        }
    }
}

pub(crate) fn refresh_timeline_policy(project: &Project, sequence: &mut Sequence) {
    refresh_timeline_policy_media(&project.media, sequence);
}

fn refresh_timeline_policy_media(media: &[Media], sequence: &mut Sequence) {
    if let Some(pending) = sequence.colour_policy.pending_media_id.as_deref() {
        let still_on_timeline = video_media_clips(&sequence.tracks)
            .iter()
            .any(|clip| clip.media_id.as_deref() == Some(pending));
        if !still_on_timeline {
            sequence.colour_policy.pending_media_id = None;
        }
    }
    consider_timeline_media(media, sequence);
}

pub(crate) fn refresh_pending_for_media(project: &mut Project, media_id: &str) {
    let (media, sequences) = (&project.media, &mut project.sequences);
    for sequence in sequences {
        if sequence.colour_policy.pending_media_id.as_deref() == Some(media_id) {
            refresh_timeline_policy_media(media, sequence);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Sequence, SequenceColourPolicy};

    #[test]
    fn working_scale_is_one_thousand_nits_for_every_master() {
        for intent in [ColourIntent::Rec709, ColourIntent::Pq, ColourIntent::Hlg] {
            let sequence = Sequence {
                colour_policy: SequenceColourPolicy {
                    intent,
                    ..Default::default()
                },
                ..Default::default()
            };
            assert_eq!(
                sequence_color(&sequence)
                    .expect("supported sequence colour")
                    .working_scale_nits,
                1000
            );
        }
    }
}
