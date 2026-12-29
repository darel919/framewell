use super::issue::Issue;
use super::timeline::{Expectation, Timeline};
use super::timing::{MICROS_PER_SECOND, time_us};
use crate::model::Rate;

const ACCESS_UNIT_SAMPLES: i64 = 1_024;
const PRIMING_SAMPLES: i64 = 2_112;
const EXPECTED_CHANNELS: i64 = 2;

#[derive(Clone, Copy)]
struct Allowances {
    frame_us: i64,
    access_unit_us: i64,
    priming_us: i64,
}

impl Allowances {
    fn new(rate: Rate, sample_rate: i64) -> Self {
        Self {
            frame_us: time_us(rate, 1),
            access_unit_us: ACCESS_UNIT_SAMPLES * MICROS_PER_SECOND / sample_rate,
            priming_us: PRIMING_SAMPLES * MICROS_PER_SECOND / sample_rate,
        }
    }
}

pub fn first_issue(expected: &Expectation, timeline: &Timeline, video: &[i64]) -> Option<Issue> {
    if !expected.has_audio {
        return None;
    }
    let audio = &timeline.audio_us;
    let sample_rate = timeline.facts.audio_sample_rate;
    if audio.is_empty() || sample_rate <= 0 {
        return Some(Issue::AudioMissing);
    }
    let channels = timeline.facts.audio_channels;
    if channels != EXPECTED_CHANNELS {
        return Some(Issue::AudioChannels {
            found: channels,
            expected: EXPECTED_CHANNELS,
        });
    }
    let allowances = Allowances::new(expected.rate, sample_rate);
    sequence_issue(audio, allowances.access_unit_us)
        .or_else(|| alignment_issue(expected, audio, video, allowances))
}

fn sequence_issue(audio: &[i64], access_unit_us: i64) -> Option<Issue> {
    audio.windows(2).find_map(|pair| {
        let step_us = pair[1] - pair[0];
        if step_us <= 0 {
            return Some(Issue::AudioOrder { at_us: pair[1] });
        }
        let excess_us = step_us - access_unit_us;
        (excess_us > access_unit_us / 2).then_some(Issue::AudioGap {
            at_us: pair[0] + access_unit_us,
            gap_us: excess_us,
        })
    })
}

fn alignment_issue(
    expected: &Expectation,
    audio: &[i64],
    video: &[i64],
    allowances: Allowances,
) -> Option<Issue> {
    let (video_start_us, video_end_us) = if expected.audio_only {
        (0, expected.duration_us)
    } else {
        (*video.first()?, *video.last()? + allowances.frame_us)
    };
    let audio_start_us = *audio.first()?;
    let audio_end_us = *audio.last()? + allowances.access_unit_us;
    start_issue(audio_start_us - video_start_us, allowances)
        .or_else(|| end_issue(audio_end_us - video_end_us, allowances))
}

fn start_issue(offset_us: i64, allowances: Allowances) -> Option<Issue> {
    if offset_us > allowances.frame_us {
        return Some(Issue::AudioStart {
            offset_us,
            limit_us: allowances.frame_us,
        });
    }
    let early_limit_us = allowances.frame_us + allowances.priming_us;
    (offset_us < -early_limit_us).then_some(Issue::AudioStart {
        offset_us,
        limit_us: early_limit_us,
    })
}

fn end_issue(offset_us: i64, allowances: Allowances) -> Option<Issue> {
    if offset_us < -allowances.frame_us {
        return Some(Issue::AudioEnd {
            offset_us,
            limit_us: allowances.frame_us,
        });
    }
    let late_limit_us = allowances.frame_us + allowances.priming_us + allowances.access_unit_us;
    (offset_us > late_limit_us).then_some(Issue::AudioEnd {
        offset_us,
        limit_us: late_limit_us,
    })
}
