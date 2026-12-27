use crate::color::hdr::Hdr;
use crate::model::{Clip, Media, Us};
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
    match &media.proxy_path {
        Some(proxy) if media.offline || (use_proxies && Hdr::of(media.colour).is_none()) => {
            SourceChoice {
                location: proxy.clone(),
                proxy: true,
            }
        }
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
