use crate::color::hdr::Hdr;
use crate::interpretation::effective_input;
use crate::model::{Clip, ColourSignal, ColourStandard, ColourTags, ColourTransfer, Media, Us};
use crate::retime;
use serde::Serialize;

const MIN_SPEED: f32 = 0.01;
const PTS_QUANTIZATION_US: Us = 1;

#[derive(Debug, Serialize)]
pub struct SourceChoice {
    location: String,
    proxy: bool,
}

impl SourceChoice {
    pub fn location(&self) -> &str {
        &self.location
    }

    pub fn is_proxy(&self) -> bool {
        self.proxy
    }
}

pub fn playback_speed(clip: &Clip) -> f32 {
    clip.speed.max(MIN_SPEED)
}

pub fn source_time(clip: &Clip, timeline_us: Us) -> Us {
    let offset = timeline_us.saturating_sub(clip.start_us);
    let elapsed = source_elapsed(clip, offset);
    if !clip.reversed {
        return clip.source_in_us.saturating_add(elapsed);
    }
    let span = retime::source_span(clip, clip.duration_us);
    let rounding = if offset > 0 { PTS_QUANTIZATION_US } else { 0 };
    let remaining = span.saturating_sub(elapsed).saturating_sub(1 + rounding);
    let remaining = if offset < clip.duration_us {
        remaining.max(0)
    } else {
        remaining
    };
    clip.source_in_us.saturating_add(remaining)
}

fn source_elapsed(clip: &Clip, offset: Us) -> Us {
    if retime::is_keyed(clip) {
        return retime::speed_curve(clip).source_at(offset);
    }
    (offset as f64 * f64::from(playback_speed(clip)) + 0.5).floor() as Us
}

pub fn source_choice(media: &Media, use_proxies: bool) -> SourceChoice {
    choose(media, use_proxies, Hdr::of(media.colour))
}

pub fn clip_source_choice(media: &Media, clip: &Clip, use_proxies: bool) -> SourceChoice {
    choose(
        media,
        use_proxies && !has_manual_input(media, clip),
        Hdr::of(clip_colour(media, clip)),
    )
}

fn choose(media: &Media, use_proxies: bool, hdr: Option<Hdr>) -> SourceChoice {
    match &media.proxy_path {
        Some(proxy) if media.offline || (use_proxies && hdr.is_none()) => SourceChoice {
            location: proxy.clone(),
            proxy: true,
        },
        _ => SourceChoice {
            location: media.uri.clone(),
            proxy: false,
        },
    }
}

pub fn source_hdr(media: &Media) -> Option<Hdr> {
    interpreted_hdr(media, false)
}

pub fn interpreted_hdr(media: &Media, use_proxies: bool) -> Option<Hdr> {
    if source_choice(media, use_proxies).is_proxy() {
        None
    } else {
        Hdr::of(media.colour)
    }
}

pub fn clip_signal(media: &Media, clip: &Clip) -> ColourSignal {
    effective_input(media, clip).signal
}

pub fn clip_colour(media: &Media, clip: &Clip) -> Option<ColourTags> {
    let signal = clip_signal(media, clip);
    let transfer = match signal.transfer {
        Some(1 | 6 | 14 | 15) => ColourTransfer::Sdr,
        Some(16) => ColourTransfer::Pq,
        Some(18) => ColourTransfer::Hlg,
        Some(_) => ColourTransfer::Other,
        None => return media.colour,
    };
    let standard = match signal.primaries {
        Some(1 | 5 | 6) => ColourStandard::Bt709,
        Some(9) => ColourStandard::Bt2020,
        Some(_) => ColourStandard::Other,
        None if matches!(transfer, ColourTransfer::Pq | ColourTransfer::Hlg) => {
            ColourStandard::Other
        }
        None => media
            .colour
            .map_or(ColourStandard::Bt709, |tags| tags.standard),
    };
    Some(ColourTags { standard, transfer })
}

pub fn decoder_signal(media: &Media, clip: &Clip) -> ColourSignal {
    if media.kind == crate::model::MediaKind::Video && has_manual_input(media, clip) {
        clip_signal(media, clip)
    } else {
        ColourSignal::default()
    }
}

pub fn has_manual_input(media: &Media, clip: &Clip) -> bool {
    [
        &clip.input_override,
        &media.input_override,
        &media.accepted_input,
    ]
    .into_iter()
    .flatten()
    .any(|input| input.signal != ColourSignal::default())
}

pub fn needs_native_interpretation(project: &crate::model::Project) -> bool {
    use super::selection::{TrackList, media_of, track_list};
    let Ok(sequence) = crate::render::output::active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| &sequence.tracks[index].clips)
        .filter(|clip| clip.enabled)
        .any(|clip| {
            media_of(project, clip).is_some_and(|media| {
                media.kind == crate::model::MediaKind::Video && has_manual_input(media, clip)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::clip_colour;
    use crate::model::{
        Clip, ColourObservation, ColourSignal, ColourStandard, ColourTags, ColourTransfer, Media,
        SourceColorEvidence,
    };

    #[test]
    fn conflicting_hdr_primaries_do_not_inherit_bt2020_from_the_transfer() {
        let container = ColourSignal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        };
        let conflicting_codec = ColourSignal {
            primaries: Some(1),
            ..container
        };
        let media = Media {
            colour: Some(ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            }),
            colour_evidence: Some(Box::new(SourceColorEvidence {
                container: vec![observation(container)],
                codec: vec![observation(conflicting_codec)],
                ..SourceColorEvidence::default()
            })),
            ..Media::default()
        };

        let colour = clip_colour(&media, &Clip::default()).expect("transfer remains known");

        assert_eq!(colour.standard, ColourStandard::Other);
        assert_eq!(colour.transfer, ColourTransfer::Pq);
    }

    #[test]
    fn missing_hdr_primaries_do_not_inherit_bt2020_from_the_transfer() {
        let media = Media {
            colour: Some(ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            }),
            colour_evidence: Some(Box::new(SourceColorEvidence {
                codec: vec![observation(ColourSignal {
                    transfer: Some(16),
                    matrix: Some(9),
                    full_range: Some(false),
                    ..ColourSignal::default()
                })],
                ..SourceColorEvidence::default()
            })),
            ..Media::default()
        };

        let colour = clip_colour(&media, &Clip::default()).expect("transfer remains known");

        assert_eq!(colour.standard, ColourStandard::Other);
        assert_eq!(colour.transfer, ColourTransfer::Pq);
    }

    fn observation(signal: ColourSignal) -> ColourObservation {
        ColourObservation {
            signal,
            ..ColourObservation::default()
        }
    }
}
