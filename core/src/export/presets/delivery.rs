use super::{BitrateRange, Codec, FrameRate, Kind, Preset};

#[derive(Clone, Copy)]
struct Rung {
    short_edge: i64,
    fps: i64,
    min_bitrate: i64,
    default_bitrate: i64,
    max_bitrate: i64,
}

const RUNG_1080P30: Rung = Rung {
    short_edge: 1080,
    fps: 30,
    min_bitrate: 8_000_000,
    default_bitrate: 12_000_000,
    max_bitrate: 16_000_000,
};
const RUNG_1080P60: Rung = Rung {
    short_edge: 1080,
    fps: 60,
    min_bitrate: 12_000_000,
    default_bitrate: 16_000_000,
    max_bitrate: 22_000_000,
};
const RUNG_1440P30: Rung = Rung {
    short_edge: 1440,
    fps: 30,
    min_bitrate: 12_000_000,
    default_bitrate: 18_000_000,
    max_bitrate: 24_000_000,
};
const RUNG_1440P60: Rung = Rung {
    short_edge: 1440,
    fps: 60,
    min_bitrate: 18_000_000,
    default_bitrate: 18_000_000,
    max_bitrate: 24_000_000,
};

const LADDER: [Rung; 4] = [RUNG_1080P30, RUNG_1080P60, RUNG_1440P30, RUNG_1440P60];

const TARGETS: [(&str, &[Rung]); 3] = [
    ("instagram-reels-v1", &LADDER),
    ("instagram-stories-v1", &[RUNG_1080P30]),
    ("tiktok-v1", &LADDER),
];

pub fn all() -> Vec<Preset> {
    TARGETS
        .iter()
        .flat_map(|&(target, rungs)| rungs.iter().map(move |&rung| preset(target, rung)))
        .collect()
}

fn preset(target: &'static str, rung: Rung) -> Preset {
    Preset {
        id: format!("{target}-{}p-{}", rung.short_edge, rung.fps),
        kind: Kind::Delivery,
        codec: Codec::H264,
        short_edge: rung.short_edge,
        frame_rate: FrameRate::whole(rung.fps),
        video_mime: Codec::H264.mime(),
        video_bitrate: rung.default_bitrate,
        video_bitrate_range: BitrateRange {
            min: rung.min_bitrate,
            max: rung.max_bitrate,
        },
        hdr: false,
        exact: true,
        delivery: Some(target),
    }
}
