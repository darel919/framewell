use super::audio_integrity;
use super::colour;
use super::geometry::Size;
use super::issue::Issue;
use super::timeline::{Expectation, Facts, Timeline};
use super::timing::{MICROS_PER_SECOND, time_us};
use crate::model::Rate;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckRequest {
    expectation: Expectation,
    timeline: Facts,
}

pub fn check(request: &str, video_us: Vec<i64>, audio_us: Vec<i64>) -> Result<Value, String> {
    let request: CheckRequest = serde_json::from_str(request).map_err(|e| e.to_string())?;
    let timeline = Timeline {
        video_us,
        audio_us,
        facts: request.timeline,
    };
    let issue = first_issue(&request.expectation, &timeline);
    serde_json::to_value(issue).map_err(|e| e.to_string())
}

fn first_issue(expected: &Expectation, timeline: &Timeline) -> Option<Issue> {
    let mut video = timeline.video_us.clone();
    video.sort_unstable();
    frame_count_issue(expected, &video)
        .or_else(|| raster_issue(expected, timeline.facts.raster))
        .or_else(|| encoding_issue(expected, &timeline.facts))
        .or_else(|| colour_issue(expected, timeline))
        .or_else(|| timing_issue(expected.rate, &video))
        .or_else(|| duration_issue(expected, &video))
        .or_else(|| audio_integrity::first_issue(expected, timeline, &video))
}

fn frame_count_issue(expected: &Expectation, video: &[i64]) -> Option<Issue> {
    frame_count_mismatch(video.len() as i64, expected.frames)
}

pub fn frame_count_mismatch(found: i64, expected: i64) -> Option<Issue> {
    (found != expected).then_some(Issue::FrameCount { found, expected })
}

fn raster_issue(expected: &Expectation, found: Size) -> Option<Issue> {
    let expected_size = expected.raster?;
    (found != expected_size).then_some(Issue::Raster {
        found,
        expected: expected_size,
    })
}

fn encoding_issue(expected: &Expectation, facts: &Facts) -> Option<Issue> {
    let mime = expected.mime.as_ref()?;
    if facts.mime.as_ref() != Some(mime) {
        return Some(Issue::Codec);
    }
    let depth = if expected.hdr { 10 } else { 8 };
    (facts.bit_depth != Some(depth)).then_some(Issue::Encoding {
        expected: depth,
        found: facts.bit_depth,
    })
}

fn colour_issue(expected: &Expectation, timeline: &Timeline) -> Option<Issue> {
    let issue = colour::first_issue(expected.hdr, timeline.facts.colour)?;
    Some(Issue::Colour { issue })
}

fn timing_issue(rate: Rate, video: &[i64]) -> Option<Issue> {
    let anchor_us = *video.first()?;
    let frame_us = time_us(rate, 1);
    for (index, &at_us) in video.iter().enumerate() {
        if index > 0 && at_us == video[index - 1] {
            return Some(Issue::RepeatedFrame { at_us });
        }
        let offset_us = at_us - (anchor_us + time_us(rate, index as i64));
        if is_off_grid(rate, offset_us) {
            return Some(Issue::OffGridFrame {
                at_us,
                offset_us,
                frame_us: frame_us / 2,
            });
        }
    }
    None
}

fn is_off_grid(rate: Rate, offset_us: i64) -> bool {
    let (num, den) = rate.parts();
    2 * num * offset_us.abs() > MICROS_PER_SECOND * den
}

fn duration_issue(expected: &Expectation, video: &[i64]) -> Option<Issue> {
    let first = *video.first()?;
    let last = *video.last()?;
    let (num, den) = expected.rate.parts();
    let frame_scaled = MICROS_PER_SECOND * den;
    let actual_scaled = (last - first) * num + frame_scaled;
    let planned_scaled = expected.duration_us * num;
    if (actual_scaled - planned_scaled).abs() <= frame_scaled {
        return None;
    }
    Some(Issue::Duration {
        actual_us: actual_scaled / num,
        planned_us: expected.duration_us,
    })
}
