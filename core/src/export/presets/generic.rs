use super::{BitrateRange, Codec, FrameRate, Kind, Preset};

const BASELINE_FPS: i64 = 30;
const CODECS: [Codec; 3] = [Codec::H264, Codec::Hevc, Codec::Av1];
const RATES: [(i64, i64); 7] = [
    (24000, 1001),
    (24, 1),
    (25, 1),
    (30000, 1001),
    (30, 1),
    (60000, 1001),
    (60, 1),
];

#[derive(Clone, Copy)]
struct Resolution {
    id: &'static str,
    short_edge: i64,
    base_bitrate: i64,
    range: BitrateRange,
}

const RESOLUTIONS: [Resolution; 3] = [
    Resolution {
        id: "720p",
        short_edge: 720,
        base_bitrate: 6_000_000,
        range: BitrateRange {
            min: 1_000_000,
            max: 15_000_000,
        },
    },
    Resolution {
        id: "1080p",
        short_edge: 1080,
        base_bitrate: 12_000_000,
        range: BitrateRange {
            min: 2_000_000,
            max: 30_000_000,
        },
    },
    Resolution {
        id: "4k",
        short_edge: 2160,
        base_bitrate: 40_000_000,
        range: BitrateRange {
            min: 8_000_000,
            max: 80_000_000,
        },
    },
];

pub fn all() -> Vec<Preset> {
    CODECS.iter().flat_map(|&codec| variants(codec)).collect()
}

fn variants(codec: Codec) -> Vec<Preset> {
    let mut presets = Vec::new();
    for resolution in RESOLUTIONS {
        for (num, den) in RATES {
            for &hdr in codec.hdr_variants() {
                presets.push(preset(codec, resolution, FrameRate { num, den }, hdr));
            }
        }
    }
    presets
}

fn preset(codec: Codec, resolution: Resolution, rate: FrameRate, hdr: bool) -> Preset {
    let hdr_suffix = if hdr { "-hdr10" } else { "" };
    Preset {
        id: format!(
            "{}-{}-{}{hdr_suffix}",
            codec.id(),
            resolution.id,
            rate.label()
        ),
        kind: Kind::Generic,
        codec,
        short_edge: resolution.short_edge,
        frame_rate: rate,
        video_mime: codec.mime(),
        video_bitrate: bitrate(resolution, rate.nominal(), codec, hdr),
        video_bitrate_range: resolution.range,
        hdr,
        exact: false,
        delivery: None,
    }
}

fn bitrate(resolution: Resolution, fps: i64, codec: Codec, hdr: bool) -> i64 {
    let frame_rate_factor = if fps > BASELINE_FPS { 1.5 } else { 1.0 };
    let hdr_factor = if hdr { 1.25 } else { 1.0 };
    (resolution.base_bitrate as f64 * frame_rate_factor * codec.efficiency() * hdr_factor).round()
        as i64
}
