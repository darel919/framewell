use super::segment::Segment;
use crate::model::{Clip, ClipKind, Media, MediaKind, TrackKind, Us};

pub fn carries(kind: TrackKind, media: &Media) -> bool {
    match kind {
        TrackKind::Video => media.kind != MediaKind::Audio,
        TrackKind::Audio => {
            media.kind == MediaKind::Audio || (media.kind == MediaKind::Video && media.has_audio)
        }
    }
}

pub fn classify(
    kind: TrackKind,
    clip_index: usize,
    clip: &Clip,
    media: Option<&Media>,
    start_us: Us,
    end_us: Us,
) -> Segment {
    match clip.kind {
        ClipKind::Media => media_segment(kind, clip_index, media, (start_us, end_us)),
        ClipKind::Title | ClipKind::Caption if kind == TrackKind::Video && clip.text.is_some() => {
            Segment::Title {
                start_us,
                end_us,
                clip_index,
            }
        }
        ClipKind::Generator if kind == TrackKind::Video && clip.generator.is_some() => {
            Segment::Generator {
                start_us,
                end_us,
                clip_index,
            }
        }
        ClipKind::Title | ClipKind::Caption | ClipKind::Generator | ClipKind::Adjustment => {
            Segment::Gap {
                start_us,
                end_us,
                black: false,
            }
        }
    }
}

fn media_segment(
    kind: TrackKind,
    clip_index: usize,
    media: Option<&Media>,
    (start_us, end_us): (Us, Us),
) -> Segment {
    match media {
        Some(media) if !(media.offline && media.proxy_path.is_none()) => {
            if carries(kind, media) {
                Segment::Clip {
                    start_us,
                    end_us,
                    clip_index,
                }
            } else {
                Segment::Gap {
                    start_us,
                    end_us,
                    black: false,
                }
            }
        }
        _ => Segment::Gap {
            start_us,
            end_us,
            black: kind == TrackKind::Video,
        },
    }
}
