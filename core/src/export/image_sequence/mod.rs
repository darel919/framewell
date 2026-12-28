#[cfg(any(target_os = "android", test))]
mod checkpoint;
#[cfg(any(target_os = "android", test))]
pub(crate) mod delivery;

use super::image_plan::Plan;
use super::image_png::{Depth, Signal};
use super::range::ExportRange;
use crate::model::{ClipKind, ColourSignal, Media, MediaKind, Project, Rate};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::hdr_display::{SequenceMaster, sequence_master, window_clips};
use serde::{Deserialize, Serialize};

pub(crate) const MAX_PIXELS: u64 = 4096 * 2160;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    pub depth: Depth,
    pub start_us: i64,
    pub end_us: Option<i64>,
}

pub(super) struct SequencePlan {
    pub frames: Plan,
    pub signal: Signal,
    pub size: (u32, u32),
    pub rate: Rate,
    pub range: ExportRange,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Quote {
    signal: Signal,
    frames: i64,
    width: u32,
    height: u32,
    rate: Rate,
    required_bytes: u64,
    start_us: i64,
    end_us: i64,
}

impl SequencePlan {
    pub fn quote(&self) -> Quote {
        Quote {
            signal: self.signal,
            frames: self.frames.count(),
            width: self.size.0,
            height: self.size.1,
            rate: self.rate,
            required_bytes: self.frames.required_bytes(),
            start_us: self.range.start_us,
            end_us: self.range.end_us,
        }
    }
}

pub(super) fn plan(project: &Project, options: &Options) -> Result<SequencePlan, String> {
    let sequence = project
        .sequence(&project.active_sequence_id)
        .ok_or("The export sequence is missing.")?;
    let range = ExportRange {
        start_us: options.start_us,
        end_us: options.end_us.unwrap_or_else(|| sequence.duration_us()),
    };
    if range.end_us > sequence.duration_us() {
        return Err("The image sequence range exceeds the timeline.".into());
    }
    let size = (sequence.width, sequence.height);
    if u64::from(size.0) * u64::from(size.1) > MAX_PIXELS {
        return Err("Image sequence output is limited to 8,847,360 pixels per frame.".into());
    }
    let rate = Rate::new(sequence.fps_num, sequence.fps_den)
        .ok_or("The sequence frame rate is invalid.")?;
    let frames = Plan::new(
        &project.name,
        range.start_us,
        range.end_us,
        rate,
        size,
        options.depth,
    )?;
    let signal = signal(project, options.depth)?;
    Ok(SequencePlan {
        frames,
        signal,
        size,
        rate,
        range,
    })
}

fn signal(project: &Project, depth: Depth) -> Result<Signal, String> {
    let sequence = project
        .sequence(&project.active_sequence_id)
        .ok_or("The export sequence is missing.")?;
    if !sequence.colour_policy.is_supported() {
        return Err("Choose a supported sequence colour master to export PNG frames.".into());
    }
    match (sequence_master(project), depth) {
        (SequenceMaster::Sdr, _) => Ok(Signal::Rec709),
        (SequenceMaster::Pq, Depth::Sixteen) => Ok(Signal::Rec2100Pq),
        (SequenceMaster::Hlg, Depth::Sixteen) => Ok(Signal::Rec2100Hlg),
        (SequenceMaster::Unresolved, _) => {
            Err("Resolve the sequence colour master before exporting PNG frames.".into())
        }
        _ => Err("HDR image sequences require 16-bit PNG.".into()),
    }
}

pub(super) struct Contributor<'a> {
    pub media: &'a Media,
    pub input: ColourSignal,
    pub transfer_override: bool,
}

pub(super) type Contributors<'a> = (Vec<Contributor<'a>>, Vec<&'a str>);

pub(super) fn contributors<'a>(
    project: &'a Project,
    plan: &SequencePlan,
    depth: Depth,
) -> Result<Contributors<'a>, String> {
    let SequencePlan { range, signal, .. } = *plan;
    let sequence = project
        .sequence(&project.active_sequence_id)
        .ok_or("The export sequence is missing.")?;
    let mut media = Vec::new();
    let mut luts = Vec::new();
    let window = Some((range.start_us, range.end_us));
    for track in track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
    {
        for clip in window_clips(track, window) {
            match clip.kind {
                ClipKind::Media => {
                    let source = original(project, clip)?;
                    let input = crate::interpretation::effective_input(source, clip).signal;
                    let transfer_override = has_transfer_override(source, clip);
                    if !media.iter().any(|known: &Contributor<'_>| {
                        known.media.id == source.id
                            && known.input == input
                            && known.transfer_override == transfer_override
                    }) {
                        validate_media(source, input, signal, depth)?;
                        media.push(Contributor {
                            media: source,
                            input,
                            transfer_override,
                        });
                    }
                }
                ClipKind::Title | ClipKind::Caption if clip.text.is_none() => {
                    return Err(format!(
                        "{} has no text style.",
                        super::content::element_name(clip, None)
                    ));
                }
                ClipKind::Generator if clip.generator.is_none() => {
                    return Err(format!(
                        "{} has no generator.",
                        super::content::element_name(clip, None)
                    ));
                }
                _ => {}
            }
            if let Some(path) = clip.lut_path.as_deref().filter(|path| !luts.contains(path)) {
                luts.push(path);
            }
        }
    }
    if signal == Signal::Rec709
        && crate::render::hdr_display::has_hdr_contributor_within(project, window)
    {
        return Err("Choose an HDR master to export HDR contributors as a PNG sequence.".into());
    }
    Ok((media, luts))
}

fn has_transfer_override(media: &Media, clip: &crate::model::Clip) -> bool {
    media
        .input_override
        .as_ref()
        .is_some_and(|input| input.signal.transfer.is_some())
        || clip
            .input_override
            .as_ref()
            .is_some_and(|input| input.signal.transfer.is_some())
}

fn original<'a>(project: &'a Project, clip: &crate::model::Clip) -> Result<&'a Media, String> {
    let source = media_of(project, clip).ok_or("An original picture is missing.")?;
    if !clip.source_profile.is_auto() {
        return Err(format!(
            "{}: PNG export requires the confirmed original input signal.",
            super::content::element_name(clip, Some(source))
        ));
    }
    let effective = crate::interpretation::effective_input(source, clip);
    if effective.confidence == crate::interpretation::InputConfidence::Unresolved {
        return Err(format!(
            "{}: PNG export requires an accepted source interpretation.",
            super::content::element_name(clip, Some(source))
        ));
    }
    let input = effective.signal;
    if hdr_of(input).is_none() && !clip.pre_mapping.is_default() {
        return Err(format!(
            "{}: the shared renderer cannot apply HDR pre-mapping to SDR input.",
            super::content::element_name(clip, Some(source))
        ));
    }
    Ok(source)
}

fn validate_media(
    media: &Media,
    input: ColourSignal,
    signal: Signal,
    depth: Depth,
) -> Result<(), String> {
    if media.kind != MediaKind::Video {
        return Err(format!(
            "{}: source pictures require a precision-preserving decoder. Imported stills are held.",
            media.name
        ));
    }
    if !matches!(
        (input.primaries, input.transfer),
        (Some(1), Some(1 | 6)) | (Some(9), Some(16 | 18))
    ) {
        return Err(format!(
            "{}: PNG export cannot interpret the recorded video colour signal.",
            media.name
        ));
    }
    let evidence = media.colour_evidence.as_deref();
    let observations = evidence.into_iter().flat_map(|e| {
        e.codec
            .iter()
            .chain(&e.container)
            .chain(e.android_format.iter())
    });
    for observation in observations {
        if observation.dynamic_metadata == Some(true) {
            return Err(format!(
                "{}: dynamic HDR metadata cannot be preserved in PNG.",
                media.name
            ));
        }
        if let Some(bits) = observation.bit_depth {
            check_depth(bits, depth).map_err(|reason| format!("{}: {reason}", media.name))?;
        }
    }
    if signal == Signal::Rec709 && hdr_of(input).is_some() {
        return Err(format!(
            "{}: HDR source requires an HDR sequence master.",
            media.name
        ));
    }
    Ok(())
}

fn hdr_of(input: ColourSignal) -> Option<crate::color::hdr::Hdr> {
    match input.transfer {
        Some(16) => Some(crate::color::hdr::Hdr::Pq),
        Some(18) => Some(crate::color::hdr::Hdr::Hlg),
        _ => None,
    }
}

pub(crate) fn check_depth(bits: u8, depth: Depth) -> Result<(), String> {
    match (bits, depth) {
        (8, _) | (10, Depth::Sixteen) => Ok(()),
        (10, Depth::Eight) => Err("10-bit source video requires 16-bit PNG.".into()),
        _ => Err("Only confirmed 8-bit and 10-bit source video can be exported.".into()),
    }
}

pub(super) fn destination_path(tree_id: &str) -> Result<String, String> {
    let path = tree_id
        .strip_prefix("primary:")
        .ok_or("Choose a folder inside Pictures on primary shared storage.")?;
    if (path == "Pictures" || path.starts_with("Pictures/"))
        && path
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.contains(['\\', '\0']))
    {
        return Ok(format!("{path}/"));
    }
    Err("Choose a folder inside Pictures on primary shared storage.".into())
}

#[cfg(test)]
mod tests {
    use super::{Depth, Options, Signal, contributors, has_transfer_override, hdr_of, plan};
    use crate::model::{
        Clip, ClipKind, ColourIntent, ColourObservation, ColourSignal, InputOverride, Media,
        MediaKind, Project, SourceColorEvidence, Track, TrackKind,
    };

    #[test]
    fn pq_delivery_requires_16_bits_for_the_selected_window() {
        let mut project = Project::default();
        let sequence = project.sequences.first_mut().expect("default sequence");
        sequence.colour_policy.intent = ColourIntent::Pq;
        sequence.tracks.push(Track {
            kind: TrackKind::Video,
            clips: vec![Clip {
                kind: ClipKind::Adjustment,
                duration_us: 150_000,
                ..Clip::default()
            }],
            ..Track::default()
        });
        let mut options = Options {
            depth: Depth::Eight,
            start_us: 10_000,
            end_us: Some(110_000),
        };
        assert!(
            plan(&project, &options)
                .err()
                .expect("HDR held")
                .contains("16-bit")
        );
        options.depth = Depth::Sixteen;
        let plan = plan(&project, &options).expect("PQ plan");
        assert!(plan.signal == Signal::Rec2100Pq);
        assert_eq!(plan.frames.count(), 3);
        assert_eq!(plan.frames.frame(0).expect("first frame").0, 10_000);
        contributors(&project, &plan, options.depth).expect("graphics-only window");
    }

    #[test]
    fn png_preflight_uses_a_saved_clip_interpretation_over_conflicting_transfer_facts() {
        let evidence = SourceColorEvidence {
            container: vec![ColourObservation {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(18),
                    matrix: Some(9),
                    full_range: Some(false),
                },
                ..ColourObservation::default()
            }],
            codec: vec![ColourObservation {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(16),
                    matrix: Some(9),
                    full_range: Some(false),
                },
                ..ColourObservation::default()
            }],
            ..SourceColorEvidence::default()
        };
        let media = Media {
            kind: MediaKind::Video,
            colour_evidence: Some(Box::new(evidence)),
            ..Media::default()
        };
        let clip = Clip {
            input_override: Some(InputOverride {
                signal: ColourSignal {
                    primaries: Some(9),
                    transfer: Some(16),
                    matrix: Some(9),
                    full_range: Some(false),
                },
            }),
            ..Clip::default()
        };
        let input = crate::interpretation::effective_input(&media, &clip).signal;
        assert_eq!(hdr_of(input), Some(crate::color::hdr::Hdr::Pq));
        assert!(has_transfer_override(&media, &clip));
    }
}
